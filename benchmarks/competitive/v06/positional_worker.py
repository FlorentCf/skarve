"""Charge Cogzilla column handling on nonconsecutive source bands."""
import json
import sys
import worker


def ordered_keys(bands,fields,columns):
    if len(bands)==1:
        return "single",list(fields)
    for name,numbers in (("source",bands),("position",range(1,len(bands)+1))):
        keys=[f"b{i}_{s}" for i in numbers for s in fields]
        if set(keys)<=columns:
            return name,keys
    raise KeyError("Unrecognized output columns "+", ".join(sorted(columns))[:180])


def evaluate(rows,bands,fields):
    raw=[s for s in fields if s!="mean"]
    schema=set(rows[0])
    mode,keys=ordered_keys(bands,raw,schema)
    ids,cols=worker.extract_columns(rows,keys,"id")
    if "mean" in fields:
        projected=[]
        for i in range(len(bands)):
            part=dict(zip(raw,cols[i*len(raw):(i+1)*len(raw)],strict=True))
            part["mean"]=[s/c if c else None for s,c in zip(part["sum"],part["count"],strict=True)]
            projected.extend(part[k] for k in fields)
        cols=projected
    return ids,cols,mode,sorted(schema)


def setup(cfg):
    import cogzilla
    import pyogrio
    bands,fields=cfg["selected"],cfg["fields"]
    groups=[[i] for i in bands] if cfg["method"]=="cogzilla-per-band" else [bands]
    options=dict(stats=[s for s in fields if s!="mean"],id_field="zone_id",max_size=0,exact=True)

    def call():
        vectors=pyogrio.read_arrow(cfg["zones"])[1]
        reader=cogzilla.open_cog(cfg["raster"],ctx=cogzilla.Context(cache_mb=128))
        ids,columns=None,[]
        for chosen in groups:
            rows=reader.zonal_stats(vectors,bands=chosen,**options).to_dicts()
            names,cols,mode,keys=evaluate(rows,chosen,fields)
            if ids is None:
                ids=names
                call.extra=dict(column_mode=mode,output_names=keys,api_calls=len(groups))
            if ids!=names:
                raise ValueError("Changed feature order")
            columns.extend(cols)
        return ids,columns,[]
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
