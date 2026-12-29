"""One resident process, with a new object for each charged trajectory."""
from hashlib import sha256
import json
import math
from pathlib import Path
import sys
import time

import worker

clock = time.perf_counter_ns


def hash_file(path):
    import hashlib
    with open(path, "rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def ids_file(zones):
    import pyogrio.raw
    meta, _, wkb, columns = pyogrio.raw.read(zones, columns=["zone_id"])
    names = columns[0].tolist()
    if len(set(names)) != len(names) or len(names) != len(wkb):
        raise ValueError("Nonunique feature identity")
    return names


def skarve_plan(cfg):
    import skarve
    disk = cfg["method"] == "plan-disk"
    if disk:
        import pyogrio.raw
    bundle = cfg["panel"] == "bundle"
    fields = cfg["fields"]
    n = cfg["bands"]
    bands = cfg.get("selected")
    keys = [f"band_{i}_{s}" if n>1 else s for i in (bands or range(1,n+1)) for s in fields]
    if bundle:
        from grid_reference import FIELDS
        keys = [k+"_sum" for k in FIELDS]

    def prepare(out, dest):
        names = None
        begin = clock()
        obj = skarve.prepare_zones(cfg["zones"], cfg["raster"], include=["zone_id"], threads=cfg["cpus"])
        out["build_ms"] = (clock()-begin)/1e6
        out["retained_bytes"] = obj.retained_bytes
        out["native_build_ms"] = obj.build_ms
        if disk:
            # SKZP v1 stores positional rows. Bind the actual ordered input and IDs
            # externally. Never infer identity from count or the answer key.
            begin = clock()
            obj.save(dest)
            obj.close()
            side = dest.with_suffix(".json")
            manifest = dict(ids=ids_file(cfg["zones"]), file=hash_file(dest),
                            zones=hash_file(cfg["zones"]))
            side.write_text(json.dumps(manifest, separators=(",", ":"), allow_nan=False))
            pin = hash_file(side)
            out["serialize_ms"] = (clock()-begin)/1e6
            out["file_bytes"] = dest.stat().st_size
            out["side_bytes"] = side.stat().st_size
            start = clock()
            if hash_file(side) != pin:
                raise ValueError("Identity sidecar changed")
            check = json.loads(side.read_bytes())
            if check["zones"] != hash_file(cfg["zones"]) or check["file"] != hash_file(dest):
                raise ValueError("Changed zones or plan")
            names = check["ids"]
            out["validation_ms"] = (clock()-start)/1e6
            begin = clock()
            obj = skarve.load_zones_plan(dest)
            if obj.rows != len(names):
                raise ValueError("Unbound rows")
            out["load_ms"] = (clock()-begin)/1e6
            out["file_sha256"], out["side_sha256"] = check["file"], pin

        def apply(path):
            if bundle:
                path = dict(zip(FIELDS, path, strict=True))
            rows = obj.zonal_stats(path, fields, bands=bands, threads=cfg["cpus"], output="records")
            if names is not None:
                for row, name in zip(rows, names, strict=True):
                    if row.setdefault("zone_id", name) != name:
                        raise ValueError("Disk ID mismatch")
            return worker.extract_columns(rows, keys)
        return apply, obj.close
    return prepare


def reducer(cfg):
    import terrio as te

    def prepare(out, dest):
        begin = clock()
        layer = te.open_vector(cfg["zones"]).layers[0]
        ids = layer.columns()["zone_id"]
        reducer, grid = None, None
        initial = (clock()-begin)/1e6

        def apply(path):
            nonlocal reducer, grid
            im = te.open_raster(path, lazy=True)
            signature = (im.shape, im.crs, im.transform)
            if reducer is None:
                start = clock()
                grid = signature
                reducer = te.ZonalReducer(layer, im.shape[2], im.shape[1], im.transform, im.crs,
                                          strip_rows=512, stats=["sum"], fractional=True)
                out["build_ms"] = initial+(clock()-start)/1e6
            if grid != signature or reducer.feature_count != len(ids):
                raise ValueError("Changed source or zones")
            stream = reducer.stream(im.nodata)
            for i, window in enumerate(reducer.windows()):
                stream.add(i, im.read(1, window=window))
            result = stream.finish()["sum"].tolist()
            return ids, [[None if math.isnan(x) else x for x in result]]
        return apply, None
    return prepare


def stencil(cfg):
    import rasterio
    import operators
    engine = cfg["method"]
    operators.imports(engine)

    def prepare(out, dest):
        plan = None

        def apply(path):
            nonlocal plan
            with rasterio.open(path) as src:
                if plan is None:
                    start = clock()
                    plan = operators.prepare(cfg, src)
                    out["build_ms"] = (clock()-start)/1e6
                    if engine == "geohalo-npz":
                        start = clock()
                        size = operators.store_npz(plan, dest)
                        plan = None
                        out["serialize_ms"] = (clock()-start)/1e6
                        side = dest.with_suffix(".json")
                        out["file_bytes"] = dest.stat().st_size
                        out["side_bytes"] = size-out["file_bytes"]
                        start = clock()
                        plan = operators.load_npz(dest)
                        out["load_ms"] = (clock()-start)/1e6
                        # GeoHalo stores its own IDs. Charge checking grid, keys and
                        # spherical correction, just as on the original operator path.
                        start = clock()
                        if plan[0] != operators.signature(src) or len(set(plan[2])) != len(plan[2]):
                            raise ValueError("Mismatched geometry keys")
                        out["validation_ms"] = (clock()-start)/1e6
                keys, cols, _ = operators.apply(plan, src, engine)
                return keys, cols
        return apply, None
    return prepare


def fresh(cfg):
    call = worker.setup(cfg)
    def prepare(out, dest):
        def apply(path):
            if path != cfg["raster"]:
                raise ValueError("Wrong single-source trajectory")
            ids, cols, _ = call()
            return ids, cols
        return apply, None
    return prepare


def setup(cfg):
    name = cfg["method"]
    original = cfg.get("grid_files", [cfg["raster"]])
    if cfg["panel"] == "fixed":
        original = [cfg["raster"]]*4
    build = (skarve_plan if name.startswith("plan") else reducer if name=="terrio-reducer" else
             stencil if name in ("geohalo-ram","geohalo-npz","extractrs-ram") else fresh)(cfg)
    batch = cfg["panel"] == "bundle" and name.startswith("plan")
    paths = [original] if batch else original
    serial = 0

    def run():
        nonlocal serial
        start = clock()
        serial += 1
        extra = {}
        dest = None
        if name in ("plan-disk", "geohalo-npz"):
            ext = "skzp" if name == "plan-disk" else "npz"
            dest = Path(cfg["folder"])/f"file-{serial}.{ext}"
        call, close = build(extra, dest)
        ids, columns, times = None, [], []
        try:
            for path in paths:
                keys, cols = call(path)
                if ids is None:
                    ids = keys
                if not ids or ids!=keys or any(len(col)!=len(ids) for col in cols):
                    raise ValueError("Changed feature order")
                columns.extend(cols)
                times.append((clock()-start)/1e6)
        finally:
            if close:
                close()
        extra["through_ms"] = times
        run.extra = extra
        run.dest = dest
        return ids, columns, times[:-1]
    return run


def serve(cfg):
    call = None
    for _ in sys.stdin:
        try:
            if call is None:
                call = setup(cfg)
                base = worker.peak_mib()
            response = worker.once(call)
            files = cfg
            if call.dest is not None:
                files = dict(cfg, operator=str(call.dest))
                response.update(file_sha256=hash_file(call.dest), side_sha256=hash_file(call.dest.with_suffix(".json")))
            response.update(open_inputs_after=worker.kept_open(files),setup_rss_mib=base)
            if call.dest is not None:
                call.dest.unlink()
                call.dest.with_suffix(".json").unlink()
            reply = json.dumps(response, separators=(",",":"), allow_nan=False)
        except Exception as exc:
            reply = json.dumps(dict(ok=False, error=f"{type(exc).__name__} {exc}"))
        print(reply, flush=True)


if __name__=="__main__":
    serve(json.loads(sys.argv[1]))
