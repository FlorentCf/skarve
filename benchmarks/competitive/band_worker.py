"""Supplementary subset queries using the same clock, result materialization and counters."""
from __future__ import annotations

import json
from pathlib import Path
import sys
import time

from worker import counters, extract_columns, kept_open, once, peak_mib


def column_keys(bands, fields):
    return [f"band_{n}_{field}" if len(bands)>1 else field for n in bands for field in fields]


def setup(config):
    import skarve
    chosen=config["selected"]
    bands=chosen or list(range(1,config["bands"]+1))
    fields=config["fields"]
    keys=column_keys(bands,fields)
    args={"threads":config["cpus"]}
    if chosen:
        args["bands"]=chosen
    zones,path=config["zones"],config["raster"]

    def call():
        table=skarve.zonal_stats(zones,path,fields,output="records",include=["zone_id"],**args)
        return *extract_columns(table,keys), []
    return call


def builder(source,destination,options):
    from skarve import Skarve
    from run import sha
    before=counters()
    cpu=time.process_time_ns()
    started=time.perf_counter_ns()
    with Skarve() as engine,engine.infuse(source) as layer:
        result=layer.compile(destination,**options)
    elapsed=(time.perf_counter_ns()-started)*1e-6
    used=(time.process_time_ns()-cpu)*1e-6
    after=counters()
    measurements=dict(ms=elapsed,cpu_ms=used,rss_mib=peak_mib(),logical_read=after["rchar"]-before["rchar"],
                      physical_read=after["read_bytes"]-before["read_bytes"],
                      logical_write=after["wchar"]-before["wchar"],bytes=Path(destination).stat().st_size)
    # Verification and inspection are outside the build clock, as in build_index.one.
    with Skarve() as engine:
        engine.verify_skv(destination)
        with engine.infuse(destination) as layer:
            view=layer.inspect()["access_layout"]
    actual={k:view[k] for k in ("chunk_edge","predictor","payload_layout","band_group","codec",
                               "summaries_available")}
    return dict(status="ok",sha256=sha(destination),actual=actual,
                fields={k:result[k] for k in ("logical_digest","leaf_chunks","encoded_payload_bytes",
                                               "physical_payloads","bands","byte_length")},
                **measurements)


def serve(config):
    call=None
    for _ in sys.stdin:
        try:
            if call is None:
                call=setup(config)
                setup_rss=peak_mib()
            response=once(call)
            response.update(open_inputs_after=kept_open(config),setup_rss_mib=setup_rss)
            reply=json.dumps(response,separators=(",",":"),allow_nan=False)
        except Exception as exc:
            reply=json.dumps(dict(ok=False,error=f"{type(exc).__name__} {exc}"))
        print(reply,flush=True)


if __name__=="__main__":
    if sys.argv[1]=="build":
        print(json.dumps(builder(sys.argv[2],sys.argv[3],json.loads(sys.argv[4])),allow_nan=False))
    else:
        serve(json.loads(sys.argv[1]))
