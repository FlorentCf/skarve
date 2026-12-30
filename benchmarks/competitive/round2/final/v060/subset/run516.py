"""Execute the existing release checks and paired clocks against the designated SHA."""
import os
from pathlib import Path
import runpy
import sys

from candidate516 import OLD, SHA

tag = os.environ["STUDY"]
mode = sys.argv.pop(1)
work, destination = map(Path,sys.argv[1:])
if os.environ["ENGINE_SHA"]!=SHA or (work/"engine.sha").read_text().strip()!=SHA:
    raise ValueError("Unexpected candidate")
if mode=="record":
    if tag!="remote-repeat":
        raise ValueError("Unexpected HTTP record")
    path = "record060.py"
elif mode!="measure":
    raise ValueError("Unknown mode")
elif tag in ("next-gate","next-depth","next-extent","next-metadata","next-smoke",
            "round-step","round-identity","round-orthogonal","final-transfer","final-admin"):
    sys.argv.insert(1,tag)
    path = "repeat.py"
elif tag in ("surface060","remote-repeat"):
    path = "surface060.py" if tag=="surface060" else "remote060.py"
elif tag in ("layout-belgium","layout-known","layout-unseen"):
    path = "layout060.py"
else:
    raise ValueError("Unexpected study")
runpy.run_path(str(OLD/path),run_name="__main__")
