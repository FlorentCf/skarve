"""Use the archived independent drivers on the new object with the original seed and RC."""
from pathlib import Path
import runpy
import sys

ROOT = Path(__file__).resolve().parents[1]
ARCHIVED = ROOT / "v06"
sys.path[:0] = [str(ROOT), str(ARCHIVED)]
from round2.handoff import SHA, RC
import contract

# The old files and their recorded hashes stay intact. Bind this process only.
contract.HEAD = SHA
if contract.BASE != RC or contract.HERE != ARCHIVED:
    raise ValueError("Wrong baseline or driver root")

if __name__ == "__main__":
    driver = sys.argv.pop(1)
    if driver not in ("smoke", "gate", "depth", "extent", "metadata", "pairs"):
        raise ValueError("Unexpected archived panel")
    work = Path(sys.argv[1])
    contract.environment(work)
    contract.environment(work, previous=True)
    runpy.run_path(str(ARCHIVED / (driver + ".py")), run_name="__main__")
