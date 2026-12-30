"""Loopback-only SKHD v1 and immutable-reader controls. No service credentials."""
import base64
from hashlib import sha256
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import traceback

from candidate060 import HERE, SHA
from loopback060 import Object, decode, clean, V1, V2, WEAK, OLD, NEW, MARK, KEY, LIMIT

SIZE, BANDS = 512, 20
SMALL = (257, 262, 283, 282)
LARGE = (65, 85, 403, 471)
OUTSIDE = (750, 750, 810, 810)
ROUNDS, LATENCY = 5, 0.012
METRICS = ["sum", "support", "mean", "min", "max", "median"]
FILES = ["remote060.py", "loopback060.py", "remote060.mjs", "candidate060.py"]


def poly(bounds):
    x, y, u, v = bounds
    return dict(type="Polygon", coordinates=[[[x,y],[u,y],[u,v],[x,v],[x,y]]])


def grids(work):
    import numpy as np
    import rasterio
    from rasterio.shutil import copy
    from rasterio.transform import from_origin
    import skarve
    source, cog, skv = (work/k for k in ("input.tif", "layers.tif", "layers.skv"))
    cells = np.arange(BANDS*SIZE*SIZE, dtype="int64").reshape(BANDS, SIZE, SIZE)
    values = (((31*cells+48271)*cells) % 65521 + 1).astype("float32") / 4
    values[cells % 29 == 0] = 0
    with rasterio.open(source, "w", driver="GTiff", width=SIZE, height=SIZE,
                       count=BANDS, crs="EPSG:3857", transform=from_origin(0, SIZE, 1, 1),
                       dtype="float32", nodata=0, tiled=True, blockxsize=128, blockysize=128) as f:
        f.write(values)
    copy(source, cog, driver="COG", BLOCKSIZE=128, COMPRESS="DEFLATE", OVERVIEWS="NONE")
    with rasterio.open(cog) as f:
        if not (np.array_equal(f.read(), values) and np.array_equal(f.read_masks()>0, values != 0)
                and f.tags(ns="IMAGE_STRUCTURE").get("LAYOUT") == "COG"):
            raise ValueError("Wrong remote fixture")
    with skarve.Skarve() as sk, sk.infuse(cog) as layer:
        info = layer.compile(skv)
        sk.verify_skv(skv)
    return dict(geotiff=cog, skv=skv), {k: info[k] for k in ("bands", "chunk_edge", "predictor")}


def spec(obj, kind, key=NEW, **http):
    location = obj.url+("?"+KEY+"="+key if key else "")
    return dict(location=location, format=kind, http=dict({"allow_http":True, "retries":0}, **http))


def carve(src, bounds=SMALL):
    return src.carve(poly(bounds), metrics=METRICS)["bands"]


def sums(rows):
    return [b.get("fractional_sum") for b in rows]


def table(item):
    import skarve
    return skarve.zonal_stats([poly(SMALL)], item, ["sum", "mean", "median"],
                              crs="EPSG:3857", output="records")


def opened(sk, obj, config):
    sources = []
    record = obj.call(lambda: sk.infuse(config), lambda s: sources.append(s) or True)
    return record, sources[0] if sources else None


def establish(sk, obj, kind, path):
    with sk.infuse(path) as local:
        answer, big = carve(local), carve(local, LARGE)
    row = dict(sums=sums(answer), big=sums(big))
    local_table = table(path)
    config = spec(obj, kind, OLD, fused_open=True, headers={"X-Test-Field":MARK})
    path1 = path.with_suffix(path.suffix+".skhd")
    with sk.infuse(config) as src:
        row["open"] = obj.drain()
        header = src.export_header()
        src.export_header(path1)
        short = src.export_header(include_directory=False)
        row["export"] = obj.drain()
        row["raw"] = decode(header, obj, kind)
        row["small"] = decode(short, obj, kind)
        row["same_file"] = path1.read_bytes() == header
        row["original"] = obj.call(lambda: carve(src), lambda b: b == answer)
        row["small_budget"] = obj.call(lambda: src.export_header(max_bytes=1), len)
    return row, header, path1, short, answer, local_table


def cold(sk, obj, kind, header, answer):
    rows = []
    obj.delay = LATENCY
    for signed in (False, True):
        for rep in range(1, ROUNDS+1):
            order = ["plain", "cache", "immutable"]
            random.Random(f"neon/{kind}/{signed}/{rep}").shuffle(order)
            for mode in order:
                opts = dict(fused_open=True, max_concurrency=4)
                if mode != "plain":
                    opts["header_cache"] = header
                if mode == "immutable":
                    opts["assume_immutable"] = True
                item = spec(obj, kind, NEW if signed else "", **opts)
                start, src = opened(sk, obj, item)
                row = dict(signed=signed, rep=rep, mode=mode, start=start)
                if src:
                    with src:
                        row["query"] = obj.call(lambda: carve(src), lambda b: b == answer)
                        row["repeat"] = obj.call(lambda: carve(src), lambda b: b == answer)
                rows.append(row)
    obj.reset()
    return rows


def alternate(sk, obj, kind, path, header, short, limit, answer, expected):
    records = {}
    pin = dict(sha256=obj.digest, byte_length=len(obj.blob), policy="trusted_manifest", etag=V1)
    modes = dict(file=dict(header_cache=path), base64=dict(header_cache_base64=base64.b64encode(header).decode()),
                 exact=dict(header_cache=header, cache_bytes=limit),
                 pinned=dict(header_cache=header, assume_immutable=True),
                 short=dict(header_cache=short))
    for mode, opts in modes.items():
        config = spec(obj, kind, **opts)
        if mode == "pinned":
            config["identity"] = pin
        start, src = opened(sk, obj, config)
        record = records[mode] = dict(start=start)
        if src:
            with src:
                record["query"] = obj.call(lambda: carve(src), lambda b: b == answer)
    tables = {}
    for key in ("plain", "signed"):
        for mode in ("default", "immutable", "explicit_false", "opt_out"):
            opts = dict(header_cache=path)
            if mode != "default":
                opts["assume_immutable"] = mode != "explicit_false"
            if mode == "opt_out":
                opts["require_strong_etag"] = False
            config = spec(obj, kind, NEW if key == "signed" else "", **opts)
            tables[key+"-"+mode] = obj.call(lambda: table(config), lambda v: v == expected)
    return records, tables


def invalid_inputs(sk, obj, kind, path, header, file, limit):
    def cached(raw=header, **extra):
        return spec(obj, kind, header_cache=raw, **extra)

    def enroll(item):
        with sk.infuse(item):
            return True

    pin = dict(sha256=obj.digest, byte_length=len(obj.blob), policy="trusted_manifest", etag=V1)
    verify = dict(pin, policy="verify")
    opt = dict(assume_immutable=True)
    altered = header[:-1]+bytes([header[-1] ^ 8])
    too_big = header+bytes(LIMIT+1-len(header))
    damaged = {"short_file":header[:-1], "corrupt_file":altered, "oversize_file":too_big}
    specs = {}
    for key, raw in damaged.items():
        dest = file.with_name(key+".skhd")
        dest.write_bytes(raw)
        specs[key] = cached(dest)
    specs.update(
        empty=cached(b""), short=cached(header[:43]), tail=cached(header[:-1]),
        magic=cached(b"----"+header[4:]), version=cached(header[:4]+b"\x07"+header[5:]),
        checksum=cached(header[:8]+bytes([header[8]^32])+header[9:]),
        compressed=cached(altered), trailing=cached(header+b"X"), oversize=cached(too_big),
        small_cache=cached(cache_bytes=limit-1), not_bytes=cached(17),
        both=cached(header_cache_path=str(file)), no_path=spec(obj,kind,header_cache_path=""),
        conflicting=spec(obj,kind,header_cache_path=str(file),header_cache_base64=base64.b64encode(header).decode()),
        bad_encoding=spec(obj,kind,header_cache_base64="!broken!"),
        moved=dict(cached(), location=obj.url+".other?"+KEY+"="+NEW),
        fragment=dict(cached(), location=obj.url+"#"+NEW),
        userinfo=dict(cached(), location=obj.url.replace("://", "://fixture:"+MARK+"@")),
        bad_etag=dict(cached(),identity=dict(pin,etag=V2)),
        bad_size=dict(cached(),identity=dict(pin,byte_length=len(obj.blob)+1)),
        missing_etag=dict(cached(),identity=dict(pin,etag=None)),
        whole_cache=dict(cached(), identity=verify),
        whole_immutable=dict(spec(obj,kind,**opt), identity=verify),
        local_cache=dict(cached(),location=str(path)),
        local_immutable=dict(location=str(path), format=kind, http=opt),
        weak_option=spec(obj,kind,require_strong_etag=False,**opt),
        weak_option_cache=cached(require_strong_etag=False,**opt),
        string_bool=cached(assume_immutable="true"),
    )
    if kind == "geotiff":
        specs["wrong_format"] = dict(cached(), format="skv")
    results = {name: obj.call(lambda: enroll(item)) for name, item in specs.items()}
    with sk.infuse(path) as src:
        results["local_export"] = obj.call(lambda: src.export_header(), len)
    return results


def validators(sk, obj, kind, expected):
    def enroll(item):
        with sk.infuse(item):
            return True

    out = {}
    for label, etag in (("weak",WEAK), ("absent",None)):
        obj.etag = etag
        config = spec(obj,kind,assume_immutable=True)
        record = out[label] = dict(open=obj.call(lambda: enroll(config)),
                                   table=obj.call(lambda: table(config), lambda v: v==expected))
        ordinary = spec(obj,kind)
        record["strict"] = obj.call(lambda: enroll(ordinary))
        # One-shot zonal_stats permits a Last-Modified validator by default.
        record["default"] = obj.call(lambda: table(ordinary), lambda v: v==expected)
        if etag == WEAK:
            item = spec(obj,kind,require_strong_etag=False)
            start, src = opened(sk, obj, item)
            record["relaxed"] = start
            if src:
                with src:
                    blobs = []
                    record["snapshot"] = obj.call(lambda: src.export_header(),
                                                  lambda b: blobs.append(b) or len(b))
                if blobs:
                    test = spec(obj,kind,assume_immutable=True,header_cache=blobs[0])
                    record["cached"] = obj.call(lambda: enroll(test))
        obj.reset()
    return out


def sticky(sk, obj, src):
    obj.reset()
    return dict(same=obj.call(lambda: carve(src), sums),
                outside=obj.call(lambda: carve(src, OUTSIDE), sums),
                exported=obj.call(lambda: src.export_header(), len),
                begin=obj.call(lambda: sk.call(dict(op="begin_verified_source_query",source=src.id)),
                               lambda _: True))


def mutation(sk, obj, kind, header, signed, immutable, phase):
    config = spec(obj, kind, NEW if signed else "", header_cache=header,
                  max_range_bytes=1<<20, max_concurrency=1, assume_immutable=immutable)
    start, src = opened(sk, obj, config)
    result = dict(start=start, signed=signed, immutable=immutable, phase=phase)
    if src:
        with src:
            if phase == "mid":
                obj.flip = True
            else:
                obj.etag = V2
                obj.ignore = phase == "ignored"
            box = LARGE if phase == "mid" else OUTSIDE if phase == "no-payload" else SMALL
            result["query"] = obj.call(lambda: carve(src, box), sums)
            result["sticky"] = sticky(sk, obj, src)
    obj.reset()
    return result


def warm_change(sk, obj, kind, header, signed, immutable, answer):
    """Default checks the all-cached read. Opt-in trusts it until the next miss."""
    cfg = spec(obj, kind, NEW if signed else "", header_cache=header, assume_immutable=immutable)
    start, src = opened(sk, obj, cfg)
    out = dict(start=start, signed=signed, immutable=immutable)
    if src:
        with src:
            out["first"] = obj.call(lambda: carve(src), lambda v: v==answer)
            obj.etag = V2
            out["reuse"] = obj.call(lambda: carve(src), lambda v: v==answer)
            out["next"] = obj.call(lambda: carve(src, LARGE), sums)
            out["sticky"] = sticky(sk, obj, src)
    obj.reset()
    return out


def transaction(sk, obj, kind, header, signed, mutate, answer):
    config = spec(obj, kind, NEW if signed else "", header_cache=header, assume_immutable=True)
    start, src = opened(sk, obj, config)
    record = dict(start=start, signed=signed, mutate=mutate)
    if src:
        with src:
            def transaction_call(phase):
                def proof(result):
                    verification = result.get("verification") or {}
                    return dict(done=result["verified_query_complete"],
                                schema=verification.get("schema"), bound=verification.get("source")==src.id)
                return obj.call(lambda: sk.call(dict(op=phase+"_verified_source_query",source=src.id)),proof)
            record["begin"] = transaction_call("begin")
            record["query"] = obj.call(lambda: carve(src), lambda v:v==answer)
            if mutate:
                obj.etag = V2
            record["end"] = transaction_call("end")
            if mutate:
                record["sticky"] = sticky(sk,obj,src)
    obj.reset()
    return record


def node(work, obj, kind, file, header):
    dest = file.with_suffix(".node.skhd")
    cfg = dict(engine=str(work/"engine/bindings/node/index.mjs"), src=str(file),
               dst=str(dest), spec=spec(obj, kind, assume_immutable=True),
               zone=poly(SMALL), metrics=METRICS)
    proc = subprocess.run(["node", HERE/"remote060.mjs"], input=json.dumps(cfg),
                          capture_output=True, text=True, timeout=90)
    result = dict(exit=proc.returncode, safe=clean(proc.stderr.encode()) and clean(proc.stdout.encode()),
                  req=obj.drain(), same=dest.exists() and dest.read_bytes()==header)
    if not proc.returncode:
        result.update(json.loads(proc.stdout))
    return result


def panel(work, kind, path):
    import skarve
    with Object(path) as obj, skarve.Skarve() as sk:
        first, header, file, short, answer, expected = establish(sk, obj, kind, path)
        results = dict(initial=first, bytes=len(obj.blob), source_digest=obj.digest)
        results["cold"] = cold(sk, obj, kind, header, answer)
        results["alternate"], results["table"] = alternate(
            sk, obj, kind, file, header, short, first["raw"]["limit"], answer, expected)
        results["reject"] = invalid_inputs(sk, obj, kind, path, header, file, first["raw"]["limit"])
        results["validators"] = validators(sk, obj, kind, expected)
        results["mutations"] = [mutation(sk, obj, kind, header, signed, imm, phase)
            for signed in (False, True) for imm in (False, True)
            for phase in ("stale", "mid", "ignored", "no-payload") if not (imm and phase=="no-payload")]
        results["transactions"] = [transaction(sk, obj, kind, header, signed, mutate, answer)
            for signed in (False, True) for mutate in (False, True)]
        results["warm_changes"] = [warm_change(sk, obj, kind, header, signed, imm, answer)
            for signed in (False, True) for imm in (False, True)]
        results["node"] = node(work, obj, kind, file, header)
        results["leftover"] = obj.drain()
    return results


def execute(work):
    if (work/"engine.sha").read_text().strip() != SHA or os.environ["ENGINE_SHA"] != SHA:
        raise ValueError("Wrong binary")
    paths, recipe = grids(work)
    result = dict(sha=SHA, recipe=recipe, latency_ms=int(LATENCY*1000), rounds=ROUNDS,
                  files={f: sha256((HERE/f).read_bytes()).hexdigest() for f in FILES})
    for kind, path in paths.items():
        print(kind, flush=True)
        result[kind] = panel(work, kind, path)
    lib = Path(os.environ["SKARVE_LIBRARY"]).resolve()
    mapped = {Path(s.split()[-1]) for s in Path("/proc/self/maps").read_text().splitlines()
              if s.endswith("/libraster_engine.so")}
    if mapped != {lib}:
        raise ValueError("Wrong library")
    result["library"] = sha256(lib.read_bytes()).hexdigest()
    return result


if __name__ == "__main__":
    try:
        work, dest = map(Path, sys.argv[1:])
        report = json.dumps(execute(work), separators=(",", ":"), sort_keys=True, allow_nan=False)
        if not clean(report.encode()):
            raise ValueError("Unsafe trace")
        dest.write_text(report+"\n")
    except Exception as exc:
        last = traceback.extract_tb(exc.__traceback__)[-1]
        reason = " ".join(x for x in ("header", "identity", "unsupported", "metadata", "codec",
            "source", "cache", "bytes", "corrupt", "length", "changed", "HTTP", "ETag", "band")
            if x.lower() in str(exc).lower())
        print(f"::error title=Remote study::{type(exc).__name__} {Path(last.filename).name} {last.lineno} {reason}")
        sys.exit(1)
