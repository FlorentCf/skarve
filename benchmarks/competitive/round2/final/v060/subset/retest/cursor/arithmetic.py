"""Recompute the launch and worker statistics without importing the study drivers."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent))
import audit_pairs as check

if __name__=="__main__":
    if not __debug__:
        raise RuntimeError("Run with Python assertions enabled")
    check.HERE = HERE
    check.EARLIER_LOSSES = HERE.parent.parent
    check.PRIOR_SELECTION = 178
    check.BUILD = "755a6a7d59b70385e6618553d69f1fdd4265665d"
    folder = Path(sys.argv[1]) if len(sys.argv)>1 else HERE
    check.admin(folder)
    check.recheck(folder)
    if (folder/"stability.csv").exists():
        check.diagnostic(folder)
