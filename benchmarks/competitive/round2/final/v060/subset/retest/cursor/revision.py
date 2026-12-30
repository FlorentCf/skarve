"""Bind this interpreter to the cursor repair. Keep all earlier studies immutable."""
from pathlib import Path
import runpy
import sys

HERE = Path(__file__).resolve().parent
RETEST = HERE.parent
START = "318b6f89fe2caf06858157fcba1b0ec61030fa9b"
SHA = "755a6a7d59b70385e6618553d69f1fdd4265665d"
PARENT = "8a91b079d5c5652b2430c2292e8ede65ce8dfb0c"
HANDOFF = 8229853677
RUNS = (52795316899, 52795321404)
old = runpy.run_path(str(RETEST/"revision.py"))
if old["SHA"]!=PARENT or old["HERE"]!=RETEST:
    raise ValueError("Unexpected strided reader study")
PREV, RELEASE, ROOT, BASE, BRANCH, automatic, earlier = (
    old[k] for k in ("PREV","RELEASE","ROOT","BASE","BRANCH","automatic","earlier"))
sys.path[:0] = [str(HERE),str(RETEST)]
earlier.SHA = earlier.original.SHA = SHA
