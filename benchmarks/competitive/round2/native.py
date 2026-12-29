"""One native v2 disk save and load plus four calls with verified internal keys."""
import hashlib
import json
from pathlib import Path
import sys
import time
import skarve
import worker

clock = time.perf_counter_ns


def setup(cfg):
    def run():
        dest = Path(cfg["native_disk"])
        start = clock()
        with skarve.prepare_zones(cfg["zones"],cfg["raster"],threads=cfg["cpus"],include=["zone_id"]) as p:
            ready = clock()
            meta = dict(build_ms=(ready-start)/1e6,native_build_ms=p.build_ms,retained_bytes=p.retained_bytes)
            p.save(dest)
        saved = clock()
        with skarve.load_zones_plan(dest) as loaded:
            opened = clock()
            meta.update(serialize_ms=(saved-ready)/1e6,load_ms=(opened-saved)/1e6)
            if loaded.included_columns!=("zone_id",):
                raise ValueError("Missing native ID column")
            cols,times,ids = [],[],None
            for _ in range(4):
                rows=loaded.zonal_stats(cfg["raster"],["sum"],threads=cfg["cpus"],output="records")
                names,values=worker.extract_columns(rows,["sum"])
                if ids is None:
                    ids=names
                if ids!=names:
                    raise ValueError("Inconsistent identity")
                cols.extend(values)
                times.append((clock()-start)/1e6)
        run.extra = dict(meta,through_ms=times)
        return ids,cols,times[:-1]
    return run


def serve(cfg):
    run=setup(cfg)
    base=worker.peak_mib()
    path=Path(cfg["native_disk"])
    for _ in sys.stdin:
        try:
            row=worker.once(run)
            raw=path.read_bytes()
            if raw[:8]!=b"SKZP\2\0\0\0":
                raise ValueError("Expected SKZP v2")
            row.update(setup_rss_mib=base,file_bytes=len(raw),file_sha256=hashlib.sha256(raw).hexdigest(),
                       open_inputs_after=worker.kept_open(dict(cfg,operator=str(path))))
            path.unlink()
            result=json.dumps(row,separators=(",",":"),allow_nan=False)
        except Exception as exc:
            result=json.dumps(dict(ok=False,error=f"{type(exc).__name__} {exc}"))
        print(result,flush=True)


if __name__=="__main__":
    serve(json.loads(sys.argv[1]))
