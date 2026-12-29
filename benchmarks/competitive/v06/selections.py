"""Charge band selection to each call. VRTs are in memory, inside the clock."""
import json
import sys
import worker


def setup(cfg):
    name = cfg["engine"]
    bands, fields = cfg["selected"],cfg["fields"]
    src, zones = cfg["raster"],cfg["zones"]
    if name.startswith(("gdal-", "exact-")):
        from osgeo import gdal
        gdal.UseExceptions()
        api = worker.gdal_api if name.startswith("gdal-") else worker.exact_api
        # Import native readers before the timed first warm query.
        api(cfg)
        def run():
            with gdal.Translate("",src,format="VRT",bandList=bands) as dataset:
                return api(dict(cfg,raster=dataset))()
    elif name=="terrio":
        import terrio
        keys = [f"raster1_b{i}_{s}" for i in bands for s in fields]
        def run():
            cols = terrio.zonal_stats(zones,src,stats=fields,bands=bands,fractional=True).columns()
            return cols["zone_id"], [cols[key] for key in keys], []
    elif name=="cogzilla":
        import cogzilla
        import pyogrio
        keys = [f"b{i}_{s}" if len(bands)>1 else s for i in bands for s in fields]
        opts = dict(stats=[s for s in fields if s!="mean"], id_field="zone_id", bands=bands,
                    max_size=0, exact=True)
        def run():
            vectors = pyogrio.read_arrow(zones)[1]
            reader = cogzilla.open_cog(src, ctx=cogzilla.Context(cache_mb=128))
            rows = reader.zonal_stats(vectors,**opts).to_dicts()
            if "mean" in fields:
                for row in rows:
                    for i in bands:
                        prefix = f"b{i}_" if len(bands)>1 else ""
                        total = row[prefix+"count"]
                        row[prefix+"mean"] = row[prefix+"sum"]/total if total else None
            return *worker.extract_columns(rows, keys, "id"), []
    else:
        raise ValueError("Unsupported band selector")
    return run


if __name__=="__main__":
    cfg = json.loads(sys.argv[1])
    call = None
    for _ in sys.stdin:
        try:
            if call is None:
                call = setup(cfg)
                rss = worker.peak_mib()
            out = worker.once(call)
            out.update(setup_rss_mib=rss, open_inputs_after=worker.kept_open(cfg))
            line = json.dumps(out, separators=(",",":"), allow_nan=False)
        except Exception as exc:
            line = json.dumps(dict(ok=False, error=f"{type(exc).__name__} {exc}"))
        print(line, flush=True)
