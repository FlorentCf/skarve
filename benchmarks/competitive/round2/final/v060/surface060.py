"""Independent SKV edge cases and cross-version reader, plus CLI and Rust API checks."""
import json
import os
from pathlib import Path
import subprocess
import sys
import traceback

from candidate060 import BASE, HERE, ROOT, SHA
from version060 import inventory, runtime
sys.path.insert(0, str(ROOT/"v06"))
import contract as c
c.HEAD, c.BASE = SHA, BASE

# Width, height, band count, storage, actual TIFF organization, internal mask
CASES = (
    (256, 257, 2, "uint16", False, False), (257, 256, 2, "uint16", False, True),
    (257, 257, 2, "uint16", False, False), (257, 257, 2, "uint16", True, True),
    (513, 255, 3, "float32", True, False), (255, 513, 3, "float32", False, True),
    (259, 301, 1, "float32", True, False), (288, 293, 1, "uint8", False, False),
    (287, 310, 5, "int8", True, False), (261, 257, 5, "uint8", False, True),
    (257, 260, 3, "int16", True, False), (265, 257, 3, "float64", True, True),
    (259, 269, 20, "float32", True, False),
)
OPTIONS = ({}, {"chunk_edge": "auto", "predictor": "auto"}, {"chunk_edge": 64},
           {"chunk_edge": 128}, {"chunk_edge": 256}, {"codec": "none"})
INVALID = (0, 63, 65, 127, 512, -1, "128", "AUTO", "0", None, True, 128.5)
CLI = (None, "auto", "64", "128", "256", "0", "127", "512", "-1", "AUTO")


def make(path, w, h, n, dtype, tiled, mask):
    import numpy as np
    from fixtures import image
    b, y, x = np.ogrid[:n, :h, :w]
    a = ((11*x + 7*y + 19*b) % 119 + 1).astype(dtype)
    if dtype.startswith("int") or dtype.startswith("float"):
        a = -a
    if dtype.startswith("float"):
        a /= 4
    if mask:
        common = ((x[0] + 3*y[0]) % 23 != 0)
        valid = np.broadcast_to(common, a.shape)
        nd = None
    else:
        common, nd = None, 0
        a[(x + 3*y + b*11) % 29 == 0] = 0
        valid = a != 0
    image(path, a, (0., 1., 0., float(h), 0., -1.), nodata=nd, mask=common,
          tiled=tiled, pixel=n < 5)
    return [[c.digest(row.tobytes()), c.digest((ok.astype("uint8")*255).tobytes())]
            for row, ok in zip(a[::-1], valid[::-1], strict=True)]


def proof(sk, path, case):
    w, h, n = case[:3]
    if path.suffix == ".skv":
        sk.verify_skv(path)
    readings = []
    with sk.infuse(path) as src:
        result = src.inspect().get("access_layout", {})
        order = list(reversed(range(n)))
        for i in range(0, n, 3):
            part = src.read_window([0, 0, w, h], order[i:i+3])
            readings.extend([[c.digest(bytes(b["values"])), c.digest(bytes(b["mask"]))]
                            for b in part["bands"]])
    return dict(pixels=readings, layout={k: result.get(k) for k in c.LAYOUT_KEYS})


def observe(fn, *args):
    try:
        return fn(*args)
    except Exception as exc:
        # Keep a failed API case in the record and proceed with the other cases.
        return dict(error=type(exc).__name__, detail=str(exc).replace(str(args[1].parent), "<fixture>")[:160])


def convert(sk, path, case, spec, opts):
    with sk.infuse(spec) as src:
        receipt = src.compile(path, **opts)
    cols = ("logical_digest", "chunk_edge", "predictor", "bands", "byte_length",
            "leaf_chunks", "encoded_payload_bytes", "physical_payloads")
    return dict(receipt={k: receipt.get(k) for k in cols},
                length=path.stat().st_size, read=proof(sk, path, case))


def refuse(sk, path, src, value):
    try:
        with sk.infuse(src) as layer:
            layer.compile(path, chunk_edge=value)
        error = None
    except Exception as exc:
        error = type(exc).__name__
    return dict(value=value, error=error, created=path.exists())


def commands(sk, folder, engine, case, tif):
    result = []
    for i, val in enumerate(CLI):
        output = folder/f"cli-{i}.skv"
        cmd = [engine/"target/release/skarve", "compile", tif, "--output", output]
        if val is not None:
            cmd.extend(["--chunk-edge", val])
        p = subprocess.run(cmd, text=True, capture_output=True, timeout=60)
        row = dict(value=val, exit=p.returncode, created=output.exists())
        if p.returncode == 0:
            row["edge"] = json.loads(p.stdout)["result"]["chunk_edge"]
            row["read"] = observe(proof, sk, output, case)
        result.append(row)
    return result


def compare(work, previous):
    import skarve
    folder = work/"shapes"
    result = []
    with skarve.Skarve() as sk:
        for i, case in enumerate(CASES):
            tif = folder/f"{i}.tif"
            old = folder/f"{i}-old.skv"
            paths = [folder/f"{i}-{j}.skv" for j in range(len(OPTIONS))]
            if previous:
                item = dict(build=observe(convert, sk, old, case, tif, {}),
                            reads=[observe(proof, sk, path, case) for path in paths])
            else:
                item = dict(params=case, expected=make(tif, *case),
                            direct=observe(proof, sk, tif, case),
                            builds=[observe(convert, sk, p, case, tif, opts)
                                    for p, opts in zip(paths, OPTIONS, strict=True)])
                if i == 2:
                    item["invalid"] = [refuse(sk, folder/f"bad-{j}.skv", tif, v) for j,v in enumerate(INVALID)]
                    item["cli"] = commands(sk, folder, work/"engine", case, tif)
            result.append(item)
    wanted = Path(os.environ["SKARVE_LIBRARY"]).resolve()
    mapped = {Path(s.split()[-1]) for s in Path("/proc/self/maps").read_text().splitlines()
              if s.endswith("/libraster_engine.so")}
    if mapped != {wanted}:
        raise ValueError("Wrong binary")
    return dict(binary=c.digest(wanted.read_bytes()), cases=result)


def rust(work):
    release = work/"engine/target/release"
    env = release/"deps"
    binary = work/"consumer"
    for dep in sorted(env.glob("libserde_json-*.rlib")):
        result = subprocess.run(["rustc", "--edition=2024", "-L", "dependency="+str(env),
            "--extern", "raster_engine="+str(release/"libraster_engine.rlib"),
            "--extern", "serde_json="+str(dep), HERE/"consumer.rs", "-o", binary])
        if result.returncode == 0:
            return json.loads(subprocess.check_output([binary]))
    raise RuntimeError("Could not compile Rust consumer")


def execute(work):
    import skarve
    folder = work/"shapes"
    folder.mkdir()
    raw = c.stamps(work, ["fixtures.py", "contract.py"])
    raw["release_files"] = {f: c.digest((HERE/f).read_bytes())
                            for f in ("surface060.py", "version060.py", "candidate060.py", "consumer.rs")}
    raw.update(inventory=inventory(work/"engine"), runtime=runtime(work/"engine"),
               rust=rust(work), current=compare(work, False))
    raw["previous"] = json.loads(subprocess.check_output(
        [sys.executable, "-B", __file__, "--previous", work], env=c.environment(work, previous=True)))
    with skarve.Skarve() as sk:
        for i, case in enumerate(CASES):
            raw["current"]["cases"][i]["old_read"] = observe(proof, sk, folder/f"{i}-old.skv", case)
    return raw


if __name__ == "__main__":
    try:
        if sys.argv[1] == "--previous":
            print(c.encode(compare(Path(sys.argv[2]), True)))
        else:
            work, dest = map(Path, sys.argv[1:])
            dest.write_text(c.encode(execute(work))+"\n")
    except Exception as exc:
        last = traceback.extract_tb(exc.__traceback__)[-1]
        print(f"::error title=Surface probe::{type(exc).__name__} {Path(last.filename).name} {last.lineno}")
        raise
