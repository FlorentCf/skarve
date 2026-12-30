"""Bind only this interpreter to the handoff. Preserve every archived source and fixture."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
PREV = HERE.parent
RELEASE = PREV.parent
ROOT = RELEASE.parents[2]
START = "d7a8b8e50c08a075c24ee6e57e5c707f4d3e63df"
SHA = "8a91b079d5c5652b2430c2292e8ede65ce8dfb0c"
PARENT = "516d5cc6d4847370806bf7aececb871689ce5e3e"
BASE = "c49fa75d281e2b8d934fb5c1d5bd436eee02842f"
BRANCH = "exp/v0.6-final"
HANDOFF = 8226682483
RUNS = (52780891060, 52780895469)
sys.path.insert(0,str(PREV))
import candidate516 as earlier

if (earlier.SHA, earlier.original.SHA, earlier.BASE, earlier.ROOT, earlier.OLD) != (
        PARENT, PARENT, BASE, ROOT, RELEASE):
    raise ValueError("Unexpected archived study")
earlier.SHA = earlier.original.SHA = SHA


def automatic(w, h, bands, dtype, old=False):
    """The last approved build always chooses 256. Test both dimensions independently."""
    byte = dtype in ("int8", "uint8")
    use128 = not old and not byte and bands >= 2 and w > 512 and h > 512
    return (128 if use128 else 256), ("none" if byte else "byte_delta_v1")
