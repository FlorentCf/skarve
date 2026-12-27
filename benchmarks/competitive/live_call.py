"""One fresh worker with no object, network session or VSI cache carried across calls."""
from __future__ import annotations

import json
import os
import sys


def adapter(config):
    """Use the ordinary query API and request the same five full-resolution statistics."""
    path = config["raster"]
    engine = config["engine"]
    if not path.startswith(("https://","http://127.0.0.1:")):
        raise ValueError("Expected HTTPS or a loopback test fixture")
    if engine.startswith("skarve"):
        options = dict(max_requests=4096, max_download_bytes=128 << 20, timeout_seconds=30)
        if path.startswith("http:"):
            options.update(allow_http=True)
        if engine == "skarve-https-tuned":
            options.update(max_concurrency=8, cache_bytes=16 << 20, fused_open=True,
                           metadata_prefetch_bytes=32768, small_read_page_bytes=32768, max_range_bytes=8 << 20)
        elif engine != "skarve-https-default":
            raise ValueError(engine)
        engine = "skarve"
        path = dict(location=path,http=options)
    elif engine.startswith(("gdal-","exact-")):
        path = "/vsicurl/"+path
    return dict(config,engine=engine,raster=path,boundary="warm-files")


def call(cfg):
    import worker
    from run import worker_cpus
    settings = adapter(cfg)
    # Dispatch to the same functions, bypassing only the metered loopback origin.
    driver = {"skarve":worker.skarve_api,"terrio":worker.terrio_api,"cogzilla":worker.cogzilla_api,
              "gdal":worker.gdal_api,"exact":worker.exact_api}[settings["engine"].split("-")[0]]
    run = driver(settings)
    answer = worker.once(run)
    answer["affinity"] = worker_cpus(os.getpid())
    answer["aggregate"] = answer["table"]
    return answer


if __name__=="__main__":
    config = json.loads(sys.argv[1])
    if sys.stdin.readline() != "run\n":
        raise RuntimeError("One request expected")
    try:
        text = json.dumps(call(config),allow_nan=False,separators=(",",":"))
    except Exception as exc:
        text = json.dumps(dict(ok=False,error=f"{type(exc).__name__} {exc}"[:300]))
    print(text,flush=True)
