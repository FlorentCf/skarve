"""Select the requested source bands in the native block partition control."""
import json
import sys
from types import SimpleNamespace

from cogzilla_blocks import pieces, combine
from positional_worker import ordered_keys
import worker


def partitions(geom,ds,bands):
    """The original planner only uses the band count and the spatial block layout."""
    header=SimpleNamespace(count=len(bands),block_shapes=ds.block_shapes,profile=ds.profile,
                           transform=ds.transform,height=ds.height,width=ds.width)
    for shape,groups in pieces(geom,header):
        batches=[[bands[i-1] for i in batch] for batch in groups]
        if [b for group in batches for b in group]!=bands:
            raise ValueError("Unexpected band order in partition")
        yield shape,batches


def values(row,bands,stats):
    _,keys=ordered_keys(bands,stats,set(row))
    for i,b in enumerate(bands):
        yield b,{s:row[keys[i*len(stats)+j]] for j,s in enumerate(stats)}


def setup(cfg):
    import cogzilla
    import pyarrow as pa
    import pyogrio
    import rasterio
    import shapely

    fields,bands=cfg["fields"],cfg["selected"]
    stats=[k for k in fields if k!="mean"]
    if cfg["boundary"]!="warm-files" or cfg["engine"]!="cogzilla-blocks" or len(set(bands))!=cfg["bands"]:
        raise ValueError("Invalid subset configuration")

    def call():
        meta,table=pyogrio.read_arrow(cfg["zones"])
        key=meta["geometry_name"]
        zone,=table["zone_id"].to_pylist()
        geom=shapely.from_wkb(table[key][0].as_py())
        with rasterio.open(cfg["raster"]) as ds:
            if ds.count!=cfg["original"] or ds.crs!=rasterio.crs.CRS.from_user_input(meta["crs"]):
                raise ValueError("Wrong source")
            requests=list(partitions(geom,ds,bands))
        if not requests:
            raise ValueError("No positive pieces")
        reader=cogzilla.open_cog(cfg["raster"],ctx=cogzilla.Context(cache_mb=cfg["cache_mib"]))
        parts={b:[] for b in bands}
        calls=[]
        for shape,groups in requests:
            batch=table.set_column(table.schema.get_field_index(key),table.schema.field(key),pa.array([shape.wkb]))
            for group in groups:
                row,=reader.zonal_stats(batch,id_field="zone_id",bands=group,
                                       stats=stats,max_size=0,exact=True).to_dicts()
                if row["id"]!=zone:
                    raise ValueError("Wrong zone")
                for b,sample in values(row,group,stats):
                    parts[b].append(sample)
                calls.append(group)
        if any(len(part)!=len(requests) for part in parts.values()):
            raise ValueError("Incomplete partition")
        call.extra=dict(source_windows=len(requests),zonal_calls=len(calls),source_groups=calls)
        return [zone],[[v] for b in bands for v in combine(parts[b],fields)],[]
    return call


if __name__=="__main__":
    cfg=json.loads(sys.argv[1])
    call=None
    for _ in sys.stdin:
        try:
            if call is None:
                call=setup(cfg)
                rss=worker.peak_mib()
            out=worker.once(call)
            out.update(setup_rss_mib=rss,open_inputs_after=worker.kept_open(cfg))
            response=json.dumps(out,separators=(",",":"),allow_nan=False)
        except Exception as exc:
            response=json.dumps(dict(ok=False,error=f"{type(exc).__name__} {exc}"))
        print(response,flush=True)
