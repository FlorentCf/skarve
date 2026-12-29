"""Frozen experimental criteria. Standard library only, including the offline checks."""
from hashlib import sha256
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
HEAD = "d4207abdd091f4b67aad7f8b9edd692af6289c0a"
BASE = "3071aa403975049a5a64cbc714c989d969875615"
CPUS = (1, 4)
SEED = "pr20/8166491999"
SHAPES = ("all", "last", "first", "spread")
LAYOUT_KEYS = ("chunk_edge", "predictor", "payload_layout", "band_group", "codec")
AUTO = "auto"
DELTA = "byte_delta_v1"
TYPES = {"byte": ("uint8", 5), "smooth": ("int16", 9),
         "noise": ("float32", 7), "double": ("float64", 3)}
# Performance transfer on the first three. Small Float64 added to losslessness controls.
DIMS = (141, 267)
CRS = "EPSG:3857"


def encode(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), allow_nan=False)


def digest(item):
    return sha256(item if isinstance(item, bytes) else encode(item).encode()).hexdigest()


def select(n, shape):
    return {"all": list(range(1, n+1)), "last": [n], "first": list(range(1, 5 if n >= 5 else 3)),
            "spread": [n, 1, 14, 7] if n == 20 else [n, 1] if n <= 4 else [n, 1, n-1, 2]}[shape]


def options(n):
    def plain(edge, predictor="none", rows=False):
        return dict(chunk_edge=edge, predictor=predictor, payload_layout="row_group_v1" if rows else "band",
                    band_group=n if rows else 4, working_bytes=(128 if rows else 64) << 20,
                    compression_level=3, codec="deflate", summaries=True)
    return dict(default={}, auto={"predictor": AUTO}, band256=plain(256), band128=plain(128),
                band64=plain(64), delta256=plain(256, DELTA), delta128=plain(128, DELTA),
                row128=plain(128, DELTA, True), row64=plain(64, DELTA, True))


def resolved(dtype, kwargs, *, previous=False):
    a = dict(chunk_edge=256, predictor="none" if previous else AUTO, payload_layout="band",
             band_group=4, codec="deflate")
    a.update({k: v for k, v in kwargs.items() if k in LAYOUT_KEYS})
    if a["predictor"] == AUTO:
        a["predictor"] = "none" if dtype in ("uint8", "int8") or a["codec"] == "none" else DELTA
    return a


def environment(work, *, previous=False):
    import os
    engine = work / ("previous/engine" if previous else "engine")
    sha = (engine.parent / "engine.sha").read_text().strip()
    if sha != (BASE if previous else HEAD):
        raise ValueError("Unexpected engine archive")
    return dict(os.environ, PYTHONPATH=f"{HERE.parent}:{engine}/bindings/python",
                SKARVE_LIBRARY=str(engine / "target/release/libraster_engine.so"))


def stamps(work, names):
    return dict(sha=HEAD, base=BASE, seed=SEED, files={f: digest((HERE/f).read_bytes()) for f in names},
                binaries={rev: digest(Path(environment(work, previous=prev)["SKARVE_LIBRARY"]).read_bytes())
                          for prev, rev in ((True, BASE), (False, HEAD))})
