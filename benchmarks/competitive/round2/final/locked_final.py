"""Replay unchanged drivers on the final candidate. The original seed and RC stay fixed."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys

from target import ROUND, ROOT, SHA, PREVIOUS, RC

sys.path[:0] = [str(ROUND),str(ROOT)]
from round2 import handoff

if handoff.SHA != PREVIOUS or handoff.RC != RC:
    raise ValueError("Unexpected archived objects")
# Bind the in-process measurement target before importing either driver.
handoff.SHA = SHA


def run():
    tag = sys.argv.pop(1)
    work, dest = map(Path,sys.argv[1:])
    if os.environ["ENGINE_SHA"]!=SHA or (work/"engine.sha").read_text().strip()!=SHA:
        raise ValueError("Different engine")
    if tag in ("next-gate","next-smoke","next-depth","next-extent","next-metadata"):
        sys.argv.insert(1,tag.removeprefix("next-"))
        runpy.run_path(str(ROUND/"locked.py"),run_name="__main__")
    elif tag in ("round-identity","round-step","round-orthogonal"):
        runpy.run_path(str(ROUND/(tag.removeprefix("round-")+".py")),run_name="__main__")
        if tag=="round-identity":
            # Use five files written by the previous Python engine as well as today's six.
            probe = subprocess.run([sys.executable,"-BS",ROUND/"check_keys.py",
                work/"engine/bindings/node/index.mjs"],text=True,capture_output=True,timeout=120)
            raw = json.loads(dest.read_bytes())
            raw["original_keys"]=dict(exit=probe.returncode,stdout=probe.stdout.splitlines())
            dest.write_text(json.dumps(raw,separators=(",",":"),allow_nan=False)+"\n")
    else:
        raise ValueError("Not a locked correctness panel")


if __name__=="__main__":
    run()
