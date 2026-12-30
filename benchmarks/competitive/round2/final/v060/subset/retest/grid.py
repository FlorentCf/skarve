"""Repeat all 24 automatic SKV pairs in the same order as the two Direct workers."""
import os
from pathlib import Path
import runpy
import sys
from revision import SHA, HERE, PREV, earlier

if __name__=="__main__":
    root = Path(sys.argv[1])
    if (os.environ["STUDY"] not in ("fresh-grid-a","fresh-grid-b") or
            os.environ["ENGINE_SHA"]!=SHA or (root/"engine.sha").read_text().strip()!=SHA):
        raise ValueError("Wrong automatic SKV grid")
    os.environ["STUDY"] = "fresh-unseen"
    earlier.HERE = HERE/"grid"
    runpy.run_path(str(PREV/"fresh516.py"),run_name="__main__")
