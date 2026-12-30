"""Independent, fixed identities for the v0.6.0 review."""
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
FINAL = HERE.parent
ROUND = FINAL.parent
ROOT = ROUND.parent
SHA = "6f9049602db87bdf02b486204a801ac706319d21"
MID = "c76e0bde460aa62d45ede8675e9ea52100a50b1b"
BASE = "c49fa75d281e2b8d934fb5c1d5bd436eee02842f"
CONTROL = "23155a0104652c80d4603c5bdca6d126e077a106"
RC = "3071aa403975049a5a64cbc714c989d969875615"
BRANCH = "exp/v0.6-final"
START = "04ceb959e7b4fae6f228f4eed5b1d4e2e86b503a"
HANDOFF = 8204965361
RUNS = (52636341168, 52636344486)
sys.path[:0] = [str(FINAL), str(ROOT)]


def bind():
    """Only substitute the frozen engine ID inside this interpreter."""
    import target
    if (target.HERE, target.SHA, target.PREVIOUS, target.RC) != (FINAL, BASE, CONTROL, RC):
        raise ValueError("Unexpected archived study")
    target.SHA = SHA
    return target
