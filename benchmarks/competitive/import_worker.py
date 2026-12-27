"""One unchanged records call with optional imports paid on a separate clock."""
import json
import os
import sys
import time

MODULES=("numpy","pyproj","pandas","pyarrow","shapely","geopandas")


def loaded():
    return {name:getattr(sys.modules[name],"__version__",None) for name in MODULES if name in sys.modules}


def trial(state,cfg):
    from worker import kept_open, once, setup
    run=setup(cfg)
    starting=loaded()
    started=time.perf_counter_ns()
    if state in ("numpy","pyproj","pandas"):
        __import__(state)
    elif state not in ("plain","minimal"):
        raise ValueError(state)
    prepared=time.perf_counter_ns()
    first=loaded()
    before=time.perf_counter_ns()
    result=once(run)
    after=time.perf_counter_ns()
    return dict(result,starting=starting,prepared=first,finished=loaded(),
                before_ns=before,after_ns=after,preparation_ns=prepared-started,
                site=not bool(sys.flags.no_site),cpus=sorted(os.sched_getaffinity(0)),
                open_after=kept_open(cfg))


if __name__=="__main__":
    try:
        row=trial(sys.argv[1],json.loads(sys.argv[2]))
    except Exception as error:
        row={"ok":False,"error_type":type(error).__name__}
    print(json.dumps(row,separators=(",",":"),allow_nan=False),flush=True)
