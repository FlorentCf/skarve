"""Frozen LAYOUTS inputs and clocks, testing default selection on both binaries."""
import os
from pathlib import Path
import sys
import traceback

from candidate060 import BASE, HERE, ROOT, SHA

sys.path.insert(0, str(ROOT/"v06"))
import contract as c
c.HEAD, c.BASE = SHA, BASE
import design as d
import pairs
from evidence import must

ROUNDS = 61
RECIPES = ("default", "auto", "delta128", "delta256", "band256", "rc-skv")
METHODS = (*RECIPES, "direct", "rc-direct")
original_identity = pairs.identity


def recipes(panel, n):
    opts = c.options(n)
    # "rc-" is the existing launcher's second binary, pinned here to c49fa75.
    return {k: opts["auto" if k == "rc-skv" else k] for k in RECIPES}


def identity(args, panel, items):
    import rasterio
    result = original_identity(args, panel, items)
    result["release_files"] = {f: c.digest((HERE/f).read_bytes())
                               for f in ("layout060.py", "candidate060.py")}
    result["dimensions"] = {}
    for name, item in items.items():
        with rasterio.open(item.src) as src:
            result["dimensions"][name] = [src.width, src.height]
    return result


def execute(work):
    panel = os.environ["STUDY"].removeprefix("layout-")
    must(panel in d.BANDS and os.environ["ENGINE_SHA"] == SHA, "Wrong experiment")
    for p, sha in ((work, SHA), (work/"previous", BASE)):
        must((p/"engine.sha").read_text().strip() == sha, "Wrong build")
    d.readers = lambda panel, n: METHODS
    d.recipes = recipes
    d.reps = lambda panel: ROUNDS
    pairs.identity = identity
    return pairs.execute(work, panel)


if __name__ == "__main__":
    work, dest = map(Path, sys.argv[1:])
    try:
        dest.write_text(c.encode(execute(work))+"\n")
    except Exception as exc:
        last = traceback.extract_tb(exc.__traceback__)[-1]
        msg = pairs.run.safe(exc, pairs.init(work)).replace("%", "%25")
        print(f"::error title=Layout stopped::{type(exc).__name__} {Path(last.filename).name} {last.lineno} {msg[:170]}")
        raise
