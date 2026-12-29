"""Public, untimed correctness panel for frozen d4207ab. Keep failed observations."""
import copy
import inspect
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import threading
import traceback

import numpy as np
import shapely
import skarve

import contact_probe
import rank_table
from contract import (CPUS, CRS, DIMS, HERE, LAYOUT_KEYS, SHAPES, TYPES, digest, encode,
                      environment, options, select, stamps)
from fixtures import (NODATA, STATS, TR, WEIGHT, collection, coverage, image, polygons, stack,
                      truth)

FILES = ("gate.py", "contract.py", "fixtures.py", "../contact_probe.py", "../rank_symmetry.py",
         "../rank_table.py")
ID = ["zone_id"]


def error(e):
    where = traceback.extract_tb(e.__traceback__)[-1]
    message = str(e).replace(str(WORK), "{scratch}").replace(str(HERE.parent), "{driver}")
    return dict(error=type(e).__name__, location=f"{Path(where.filename).name}:{where.lineno}",
                reason=message[:480])


def observe(fn, *args, **kwargs):
    try:
        return fn(*args, **kwargs)
    except Exception as exc:
        return error(exc)


def negative(fn, *args, **kwargs):
    try:
        response = fn(*args, **kwargs)
    except Exception as exc:
        return error(exc)
    if hasattr(response, "close"):
        response.close()
    return {"accepted": True}


def sanitize(x):
    if isinstance(x, (list, tuple)):
        return [sanitize(v) for v in x]
    if isinstance(x, dict):
        return {k: sanitize(v) for k, v in x.items()}
    if isinstance(x, float) and not math.isfinite(x):
        return str(x)
    if isinstance(x, np.generic):
        return sanitize(x.item())
    return x


def store(rows):
    safe = sanitize(rows)
    key = digest(safe)
    TABLES.setdefault(key, safe)
    return key


def table(fn, *args, **kwargs):
    return store(observe(fn, *args, output="records", **kwargs))


def compile_tif(tif, path, **opts):
    with skarve.Skarve() as engine, engine.infuse(tif) as src:
        receipt = src.compile(str(path), **opts)
        engine.verify_skv(str(path))
        return {k: receipt.get(k) for k in LAYOUT_KEYS}


def matrix(root, tif, skv, zones, stats, *, weights=None, crs=None, tile=None):
    """Same ordered rows through fresh, retained and loaded plans. Full values deduplicated."""
    trials = {}
    kw = dict(include=ID, crs=crs)
    plan_path = root/"test.skzp"
    with skarve.prepare_zones(zones, tif, **kw, tile_size=tile, threads=4) as plan:
        plan.save(plan_path)
        with skarve.load_zones_plan(plan_path) as loaded:
            for n in CPUS:
                for raster in [tif, skv]:
                    opts = dict(threads=n, weights=weights)
                    key = f"{n}/{raster.suffix[1:]}"
                    trials[key] = dict(fresh=table(skarve.zonal_stats, zones, raster, stats, **kw, **opts),
                                       plan=table(plan.zonal_stats, raster, stats, **opts),
                                       disk=table(loaded.zonal_stats, raster, stats, **opts))
    return trials


def contact(root, name):
    args = contact_probe.GRIDS[name]
    keys, zones, tif, skv = contact_probe.build(root, *args)
    return dict(keys=keys, grid=args, trials=matrix(root, tif, skv, zones, list(contact_probe.FIELDS)))


def north(root):
    tr = (4e6, 1., 0., 4e6+16, 0., -1.)
    data = np.full((16, 16), contact_probe.NODATA, dtype="int16")
    shapes = {}
    for j, (role, values) in enumerate(contact_probe.VALUES.items()):
        data[[11, 10, 9], 4+j] = values
        for i in range(41):
            x = 4e6+4+j
            shapes[f"{role}_{i}"] = shapely.box(x, 4e6+4, x+.5, 4e6+6+i*2.**-31)
    tif = image(root/"north.tif", data, tr, nodata=contact_probe.NODATA)
    skv = tif.with_suffix(".skv")
    compile_tif(tif, skv, predictor="auto")
    return dict(keys=list(shapes), grid=contact_probe.GRIDS["shift"],
                trials=matrix(root, tif, skv, collection(shapes), list(contact_probe.FIELDS), crs=CRS))


def ranks(root):
    tif, zones, skv = rank_table.fixture(root)
    ones = image(root/"weights.tif", np.ones((16, 16), "int16"), (0., 1., 0., 16., 0., -1.))
    out = {}
    for prefix in ("", "weighted_"):
        for tag, fields in [("single", rank_table.CLASSES),
                            ("all", rank_table.RANKS+rank_table.CLASSES+["frac"])]:
            out[prefix+tag] = matrix(root, tif, skv, zones, [prefix+f for f in fields],
                                     weights=ones if prefix else None, tile=(8, 8))
    return out


def layers(root):
    shapes = polygons()
    zones = collection(shapes)
    cells = coverage(shapes, 32, 32, TR[0], TR[3])
    y, x = np.indices((32, 32))
    a = ((x+2*y) % 7+1).astype("float32")
    b = ((x*13+y) % 17-11).astype("float32")
    b[(x+3*y) % 5 == 0] = NODATA
    c = b.copy()
    c[0, :3] = [np.nan, np.inf, -np.inf]
    c[1::4, 2::5] = np.nan
    w1 = ((3*x+y) % 8).astype("float32")
    w2 = ((x+2*y) % 5+1).astype("float32")
    w2[::5, 1::3] = NODATA
    wt = image(root/"weights1.tif", w1)
    wu = image(root/"weights2.tif", w2, nodata=NODATA)
    orig = image(root/"template.tif", a)
    mask1, mask2 = (x+y) % 3 != 0, (x-y) % 7 != 0
    inputs = []
    for key, arr, mask, scale, nd, extra, weight in [
        ("reference", a, None, None, None, {}, None),
        ("new", b, None, None, NODATA, {}, None),
        ("one", a, mask1, None, None, {"weights": wt}, w1),
        ("two", a, mask2, None, None, {"weights": wu}, w2),
        ("scaled", b, None, (.5, 3.), NODATA, {"weights": wt, "nodata": [0]}, w1),
        ("missing", np.full_like(a, NODATA), None, None, NODATA, {"weights": wu}, w2),
        ("area", np.full_like(a, 9), mask1, None, None, {"weights": "area"}, None),
        ("nonfinite", c, None, None, NODATA, {}, None),
    ]:
        valid = np.isfinite(arr) & (arr != NODATA)
        if mask is not None:
            valid &= mask
        if "nodata" in extra:
            valid &= arr != 0
        data = arr if not scale else arr*scale[0]+scale[1]
        area = extra.get("weights") == "area"
        oracle = truth(cells, data, valid, weight, area)
        fields = STATS+(WEIGHT if weight is not None else ["weighted_mean"] if area else [])
        tif = image(root/(key+".tif"), arr, nodata=nd, mask=mask, scale=scale)
        skv = tif.with_suffix(".skv")
        result = observe(compile_tif, tif, skv, predictor="auto", chunk_edge=64)
        for path in (tif, skv):
            inputs.append((path.name, path, extra, fields, oracle, result))
    inputs.append(("numpy", c, dict(nodata=NODATA, transform=TR, raster_crs=CRS),
                   STATS, truth(cells, c, np.isfinite(c) & (c != NODATA)), None))
    many = np.stack([a, b, a*3])
    multi = image(root/"multi.tif", many, nodata=NODATA)
    compile_tif(multi, multi.with_suffix(".skv"), predictor="auto", chunk_edge=64)
    for indices in ([2], [3, 1, 2]):
        wanted = [dict(zone_id=k) for k in shapes]
        for i in indices:
            for dst, row in zip(wanted, truth(cells, many[i-1], many[i-1] != NODATA), strict=True):
                prefix = f"band_{i}_" if len(indices)>1 else ""
                dst.update({prefix+k: row[k] for k in STATS})
        for path in (multi, multi.with_suffix(".skv")):
            inputs.append((str(len(indices))+path.name, path, {"bands": indices}, STATS, wanted, None))
    out = dict(cases={})
    with skarve.prepare_zones(zones, orig, crs=CRS, include=ID, tile_size=(8, 8), threads=4) as plan:
        path = root/"compiled.skzp"
        plan.save(path)
        out["bytes"] = plan.retained_bytes
        out["file_bytes"] = path.stat().st_size
        with skarve.load_zones_plan(path) as loaded:
            for j, (name, ras, opts, fields, oracle, layout) in enumerate(inputs):
                result = out["cases"][name] = dict(expected=store(oracle), layout=layout)
                for n in (CPUS if j % 2 else CPUS[::-1]):
                    extra = dict(**opts, threads=n)
                    result[str(n)] = dict(
                        fresh=table(skarve.zonal_stats, zones, ras, fields, crs=CRS, include=ID, **extra),
                        plan=table(plan.zonal_stats, ras, fields, **extra),
                        dispatch=table(skarve.zonal_stats, plan, ras, fields, **extra),
                        disk=table(loaded.zonal_stats, ras, fields, **extra))
            out["after"] = table(plan.zonal_stats, orig, STATS, threads=1)
    return out


def identity(root):
    zones = collection(polygons())
    arr = np.arange(1024, dtype="int16").reshape(32, 32)
    image_path = image(root/"template.tif", arr)
    altered = copy.deepcopy(zones)
    fs = altered["features"]
    fs[0]["properties"], fs[1]["properties"] = fs[1]["properties"], fs[0]["properties"]
    shuffled = copy.deepcopy(zones)
    shuffled["features"].reverse()
    out = {}
    for name, template in [("original", zones), ("renamed", altered), ("reordered", shuffled)]:
        path = root/(name+".skzp")
        with skarve.prepare_zones(template, image_path, crs=CRS, include=ID, threads=1) as p:
            p.save(path)
            row = out[name] = dict(file=digest(path.read_bytes()), bytes=path.stat().st_size,
                                   fresh=table(skarve.zonal_stats, template, image_path, ["sum"], crs=CRS, include=ID),
                                   plan=table(p.zonal_stats, image_path, ["sum"]))
            with skarve.load_zones_plan(path) as disk:
                row["disk"] = table(disk.zonal_stats, image_path, ["sum"])
                if name == "original":
                    out["binding"] = {}
                    for label, target in [("plan", p), ("disk", disk)]:
                        failures = out["binding"][label] = {}
                        for tag, a, transform, crs in [
                            ("shift", arr, (1000.5, *TR[1:]), CRS),
                            ("rotation", arr, (*TR[:2], .125, *TR[3:]), CRS),
                            ("width", arr[:, :-1].copy(), TR, CRS),
                            ("height", arr[:-1], TR, CRS),
                            ("ulp", arr, (math.nextafter(1000., math.inf), *TR[1:]), CRS),
                            ("crs", arr, TR, "EPSG:4326"),
                            ("reverse", arr, (1000., 1., 0., 2000., 0., 1.), CRS),
                        ]:
                            failures[tag] = negative(target.zonal_stats, a, ["sum"], transform=transform,
                                                     raster_crs=crs, output="records")
                        failures["overwrite"] = negative(skarve.zonal_stats, target, image_path, ["sum"],
                                                         include=ID, output="records")
                    row["closed"] = None
        row["closed"] = negative(p.zonal_stats, image_path, ["sum"], output="records")
    raw = (root/"original.skzp").read_bytes()
    out["damage"] = {}
    with skarve.Skarve() as session:
        start = session.call({"op": "stats"})
        for tag, contents in [("short", raw[:21]), ("truncated", raw[:-1]), ("trailing", raw+b"X"),
                              ("magic", b"XXXX"+raw[4:]), ("version", raw[:4]+b"\x09"+raw[5:]),
                              ("digest", raw[:8]+bytes([raw[8]^1])+raw[9:]),
                              ("payload", raw[:-1]+bytes([raw[-1]^1])), ("limit", b"")]:
            p = root/(tag+".skzp")
            p.write_bytes(contents)
            if tag == "limit":
                # Sparse file, no payload allocation. Test the metadata admission guard.
                with p.open("rb+") as f:
                    f.truncate(2*start["max_bytes"]+1)
            out["damage"][tag] = negative(skarve.load_zones_plan, p, engine=session)
            p.unlink()
        out["before"], out["after"] = start, session.call({"op": "stats"})
    out["prepare_params"] = list(inspect.signature(skarve.prepare_zones).parameters)
    out["limit_kw"] = negative(skarve.prepare_zones, zones, image_path, crs=CRS, max_bytes=1)
    return out


def cancellation(root):
    tif = image(root/"cancel.tif", np.ones((256, 256), "int16"),
                (0., 1., 0., 256., 0., -1.), tiled=True)
    shape = shapely.Polygon([(0, 0), (256, 0), (120, 255)])
    many = [shape.wkb]*15000
    with skarve.Skarve() as session:
        def stats():
            return session.call({"op": "stats"})
        out = dict(before=stats())
        # Keep the source open during cancellation so an opening step cannot absorb the signal.
        with session.infuse(tif) as raster:
            out["open"] = stats()
            def prepare():
                out["call"] = negative(skarve.prepare_zones, many, raster, crs=CRS, threads=1, engine=session)
            t = threading.Thread(target=prepare)
            t.start()
            while t.is_alive():
                session.cancel()
                t.join(.0005)
            out["after"] = stats()
            with skarve.prepare_zones(many[:2], raster, crs=CRS, threads=1, engine=session) as p:
                out["retained"] = stats()
                out["retry"] = table(p.zonal_stats, raster, ["count"])
        out["end"] = stats()
    return out


def sample_proof(array, valid):
    return [dict(samples=digest(a.tobytes()), mask=digest((mask.astype("uint8")*255).tobytes()))
            for a, mask in zip(array, valid, strict=True)]


def read(src, size, order):
    h, w = size
    results = []
    for i in range(0, len(order), 3):
        part = src.read_window([0, 0, w, h], order[i:i+3])
        for item in part["bands"]:
            results.append(dict(samples=digest(bytes(item["values"])), mask=digest(bytes(item["mask"]))))
    return results


def zonal_stack(data, valid, shapes):
    n, h, w = data.shape
    cells = coverage(shapes, w, h, 0, h)
    results = {}
    for shape in SHAPES:
        ids = select(n, shape)
        rows = [dict(zone_id=k) for k in shapes]
        for j in ids:
            prefix = f"band_{j}_" if len(ids)>1 else ""
            for row, (key, mass) in zip(rows, cells.items(), strict=True):
                active = valid[j-1] & (mass > 0)
                den = math.fsum(mass[active].tolist())
                values = data[j-1][active]
                num = math.fsum((mass[active]*values).tolist())
                row.update({prefix+"count": den, prefix+"sum": num, prefix+"mean": num/den if den else None,
                            prefix+"min": float(values.min()) if den else None,
                            prefix+"max": float(values.max()) if den else None})
        results[shape] = store(rows)
    return results


def inspect_path(path, n, zones):
    with skarve.Skarve() as engine:
        if path.suffix == ".skv":
            engine.verify_skv(str(path))
        with engine.infuse(path) as src:
            layout = src.inspect().get("access_layout", {})
            raw = src.metadata["rawMetadata"]["bands"]
            out = dict(file=digest(path.read_bytes()), bytes=path.stat().st_size,
                       layout={k: layout.get(k) for k in LAYOUT_KEYS},
                       types=[b["scalarType"] for b in raw],
                       metadata=[{k: b.get(k) for k in ("nodata", "noData", "scale", "offset")} for b in raw],
                       read=observe(read, src, DIMS, list(range(n-1, -1, -1))))
    out["queries"] = {f"{c}/{shape}": table(skarve.zonal_stats, zones, path,
                     ["count", "sum", "mean", "min", "max"], crs=CRS, include=ID, threads=c,
                     bands=select(n, shape) if shape!="all" else None) for c in CPUS for shape in SHAPES}
    return out


def stacks(root, kind):
    tif = root/(kind+".tif")
    data, valid = stack(tif, kind)
    n, h, w = data.shape
    shapes = {"whole": shapely.box(0, 0, w, h), "edge": shapely.box(w-4.5, 0, w+1, 21.25),
              "interior": shapely.box(12.75, 4.5, 252.25, 136.5), "small": shapely.box(2, 5, 2.5, 5.25)}
    zones = collection(shapes)
    out = dict(oracle=zonal_stack(data, valid, shapes), raw=sample_proof(data[::-1], valid[::-1]),
               source=observe(inspect_path, tif, n, zones), outputs={})
    for label, kwargs in {**options(n), "uncompressed": {"codec": "none", "predictor": "auto"},
                          "override": {"codec": "none", "predictor": "byte_delta_v1"},
                          "legacy": {}, "legacy_delta": {"predictor": "byte_delta_v1"}}.items():
        target = root/(label+".skv")
        if label.startswith("legacy"):
            result = subprocess.run([sys.executable, "-B", __file__, "--previous", str(tif),
                                     str(target), encode(kwargs)], capture_output=True, text=True,
                                    env=environment(WORK, previous=True))
            receipt = json.loads(result.stdout) if result.returncode == 0 else {"exit": result.returncode}
        else:
            receipt = observe(compile_tif, tif, target, **kwargs)
        out["outputs"][label] = dict(options=kwargs, receipt=receipt,
                                     answer=observe(inspect_path, target, n, zones) if target.exists() else None)
    for label, opts in [("budget", {"working_bytes": (16<<20)-1}), ("unknown", {"predictor": "invalid"})]:
        path = root/(label+".skv")
        out[label] = dict(result=negative(compile_tif, tif, path, **opts), partial=path.exists())
    return out


if __name__ == "__main__":
    if sys.argv[1] == "--previous":
        WORK = Path(sys.argv[2]).parent
        print(encode(observe(compile_tif, Path(sys.argv[2]), Path(sys.argv[3]), **json.loads(sys.argv[4]))))
    else:
        WORK, dest = map(Path, sys.argv[1:])
        TABLES = {}
        groups = {}
        for tag, fn, args in [
            *(("x-"+name, contact, (name,)) for name in contact_probe.GRIDS),
            ("y-shift", north, ()), ("ties", ranks, ()), ("layers", layers, ()),
            ("identity", identity, ()), ("cancel", cancellation, ()),
            *(("stack-"+kind, stacks, (kind,)) for kind in TYPES),
        ]:
            folder = WORK/"contract"/tag
            folder.mkdir(parents=True)
            print("Checking", tag, flush=True)
            groups[tag] = observe(fn, folder, *args)
        payload = dict(**stamps(WORK, FILES), results=groups, tables=TABLES)
        dest.write_text(encode(sanitize(payload))+"\n")
