"""Run one release study without editing the implementation or original measurement drivers."""
import json
import os
from pathlib import Path
import runpy
import sys

from revision import HERE, PREV, RELEASE, SHA


def fixed_remote(work, dest):
    """Keep the original HTTP layout as a control alongside the new 512-square default."""
    import remote060 as remote
    import skarve
    make = remote.grids

    def grid(folder):
        paths, _ = make(folder)
        skv = folder/"explicit.skv"
        with skarve.Skarve() as sk, sk.infuse(paths["geotiff"]) as src:
            info = src.compile(skv, chunk_edge=128)
            sk.verify_skv(skv)
        return dict(paths, skv=skv), {k: info[k] for k in ("bands","chunk_edge","predictor")}

    remote.grids = grid
    result = json.dumps(remote.execute(work), separators=(",", ":"), sort_keys=True, allow_nan=False)
    if not remote.clean(result.encode()):
        raise ValueError("Unsafe trace")
    dest.write_text(result+"\n")


def main():
    mode, tag = sys.argv.pop(1), os.environ["STUDY"]
    work, dest = map(Path, sys.argv[1:])
    if os.environ["ENGINE_SHA"]!=SHA or (work/"engine.sha").read_text().strip()!=SHA:
        raise ValueError("Wrong revision")
    if mode=="record" and tag in ("remote-repeat","remote-128"):
        script = RELEASE/"record060.py"
    elif mode!="measure":
        raise ValueError("Unexpected recording mode")
    elif tag in ("local516","query516"):
        script = PREV/(tag+".py")
    elif tag=="remote-128":
        return fixed_remote(work,dest)
    elif tag=="spans-check":
        script = HERE/"spans.py"
    elif tag.startswith("fresh-"):
        # Change only the selected entry list. The original source of the clock stays pinned.
        import candidate516
        candidate516.HERE = HERE
        script = PREV/("direct516.py" if tag.startswith("fresh-direct-") else "fresh516.py")
    else:
        sys.argv.insert(1,mode)
        script = PREV/"run516.py"
    runpy.run_path(str(script),run_name="__main__")


if __name__=="__main__":
    main()
