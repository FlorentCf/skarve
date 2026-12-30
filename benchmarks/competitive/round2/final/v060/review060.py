"""Independent per-pixel, version and cross-binary SKV checks. No array dependency."""
from array import array
from hashlib import sha256
import json
import re
import sys

from candidate060 import BASE, HERE, RC, ROOT, SHA
from controls060 import must, read_json, rec
import version060
import surface060 as s

# Keep the original backward-read control bound to 3071aa4 for the locked checks.
rec.contract.BASE = RC


def load(tag):
    meta = rec.validated(tag)
    raw = read_json(rec.PUBLIC/tag/"probes.json")
    must(raw["sha"]==SHA and raw["base"]==BASE and raw["seed"]==rec.contract.SEED and
         raw["binaries"]=={SHA:meta["binaries"]["libraster_engine.so"],
                           BASE:meta["binaries"]["previous.so"]}, "Wrong target or control")
    for folder, key in [(HERE,"release_files"),(ROOT/"v06","files")]:
        for name, digest in raw[key].items():
            path = (folder/name).resolve()
            must(path.is_relative_to(ROOT) and sha256(path.read_bytes()).hexdigest()==digest,
                 "Unexpected input "+name)
    return meta, raw


def automatic(w, h, bands, dtype, old=False):
    byte = dtype in ("int8","uint8")
    edge = 128 if not (old or byte or bands==1 or min(w,h)<=256) else 256
    return edge, "none" if byte else "byte_delta_v1"


def regenerate(w, h, bands, dtype, tiled, mask):
    """Build raw samples and validity in reverse band order with ordinary Python scalars."""
    code = {"int8":"b", "uint8":"B", "int16":"h", "uint16":"H", "float32":"f", "float64":"d"}[dtype]
    factor = -0.25 if dtype.startswith("float") else -1 if dtype.startswith("int") else 1
    result = []
    for band in reversed(range(bands)):
        values, valid = array(code), bytearray()
        for row in range(h):
            for col in range(w):
                ok = ((col+3*row)%23 if mask else (col+3*row+11*band)%29) != 0
                valid.append(255 if ok else 0)
                value = ((11*col+7*row+19*band)%119+1)*factor
                values.append(value if mask or ok else 0)
        if sys.byteorder!="little":
            values.byteswap()
        result.append([sha256(values.tobytes()).hexdigest(), sha256(valid).hexdigest()])
    return result


def surface():
    meta, raw = load("surface060")
    must(set(raw["release_files"])=={"surface060.py","candidate060.py","version060.py","consumer.rs"}
         and set(raw["files"])=={"fixtures.py","contract.py"}, "Incomplete release references")
    must(raw["inventory"]==version060.inventory() and version060.consistent(raw["inventory"]),
         "Version metadata changed")
    errors = []

    def require(ok, label):
        if not ok:
            errors.append(label)

    runtime, rs = raw["runtime"], raw["rust"]
    require(runtime["python"]==version060.VERSION and set(runtime["cli"])=={"rust","node","python"} and
            all(r["exit"]==0 and r["output"].startswith("skarve 0.6.0 (") for r in runtime["cli"].values()),
            "CLI or Python version")
    valid = ["auto",64,128,256]
    values = valid+[0,127,512,"128","AUTO",None,1.25,True,-1]
    require(rs["roundtrip"] and rs["default"]=="auto" and rs["trials"]==
            [[v,v if v in valid else None] for v in values], "Rust serde")
    require(rs["url"] and rs["bucket"]==[True]*3, "Rust canonical keys")
    for side, sha in [("current",SHA),("previous",BASE)]:
        must(raw[side]["binary"]==raw["binaries"][sha], "Loaded library mismatch")
    stats = dict(rasters=0, input_samples=0, builds=0, cross_reads=0, cli_valid=0,
                 cli_invalid=0, json_invalid=0, selected=[])
    for i, (case, item, old) in enumerate(zip(s.CASES, raw["current"]["cases"],
                                             raw["previous"]["cases"], strict=True)):
        label = "case "+str(i)
        w,h,n,dtype = case[:4]
        edge,pred = automatic(w,h,n,dtype)
        stats["rasters"] += 1
        stats["input_samples"] += w*h*n
        stats["selected"].append(edge)
        must(item["params"]==list(case) and item["expected"]==regenerate(*case), "Changed generated fixture")
        require(item["direct"].get("pixels")==item["expected"], label+" TIFF")
        all_builds = [(v, opt, cross, False) for v,opt,cross in zip(
            item["builds"],s.OPTIONS,old["reads"],strict=True)]
        all_builds.append((old["build"], {}, item["old_read"], True))
        for j, (build, opts, cross, prev) in enumerate(all_builds):
            key = f"{label} build {j}"
            size = opts.get("chunk_edge")
            if size in (None,"auto"):
                size = 256 if prev else edge
            codec = opts.get("codec","deflate")
            expected = dict(chunk_edge=size, predictor="none" if codec=="none" else pred,
                            codec=codec,payload_layout="band",band_group=4)
            receipt = build.get("receipt",{})
            read = build.get("read",{})
            require(read.get("layout")==expected and receipt.get("chunk_edge")==size and
                    receipt.get("predictor")==expected["predictor"] and receipt.get("bands")==n and
                    receipt.get("byte_length")==build.get("length") and
                    receipt.get("leaf_chunks")==((w-1)//size+1)*((h-1)//size+1)*n,
                    key+" layout")
            require(read.get("pixels")==item["expected"], key+" samples or validity")
            require("pixels" in read and cross==read, key+" cross-read")
            stats["builds"] += 1
            stats["cross_reads"] += 1
        if i == 2:
            for opts, row in zip(s.INVALID, item["invalid"], strict=True):
                require(row["value"]==opts and row["error"] and not row["created"],
                        "Invalid edge "+str(opts))
                stats["json_invalid"] += 1
            for value,row in zip(s.CLI, item["cli"], strict=True):
                must(row["value"]==value,"Missing CLI test")
                if value in (None,"auto","64","128","256"):
                    want = int(value) if value not in (None,"auto") else edge
                    require(row["exit"]==0 and row["created"] and row["edge"]==want and
                            row["read"].get("pixels")==item["expected"], "CLI edge "+str(value))
                    stats["cli_valid"] += 1
                else:
                    require(row["exit"]!=0 and not row["created"],"CLI refused "+str(value))
                    stats["cli_invalid"] += 1
    return dict(source=meta["run"], errors=errors, runtime=runtime, versions=raw["inventory"]["versions"],
                **stats)


if __name__ == "__main__":
    print(json.dumps(surface(), indent=2))
