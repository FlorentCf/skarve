"""Pin this review to Neon's five-file change. Keep the approved baseline and the prior schedules."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
OLD = HERE.parent
ROOT = OLD.parents[2]
START = "9e51d4dab665903a6767b2121ac85e54594c24ed"
SHA = "516d5cc6d4847370806bf7aececb871689ce5e3e"
PARENT = "6f9049602db87bdf02b486204a801ac706319d21"
BASE = "c49fa75d281e2b8d934fb5c1d5bd436eee02842f"
HANDOFF = 8216772879
RUNS = (52716403776, 52716407248)
BRANCH = "exp/v0.6-final"
sys.path.insert(0,str(OLD))
import candidate060 as original

if (original.SHA,original.BASE,original.ROOT,original.HERE)!=(PARENT,BASE,ROOT,OLD):
    raise ValueError("Unexpected original driver")
# Run each evaluation in its own interpreter. Keep all original files and seeds.
original.SHA = SHA
