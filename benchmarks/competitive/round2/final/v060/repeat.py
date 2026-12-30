"""Replay the archived drivers without editing them or any engine source."""
import os
from pathlib import Path
import runpy
import sys

from candidate060 import BASE, FINAL, SHA, bind

target = bind()
tag = sys.argv[1]
work = Path(sys.argv[2])
if os.environ["ENGINE_SHA"] != SHA or (work / "engine.sha").read_text().strip() != SHA:
    raise ValueError("Wrong candidate")
if tag in ("final-transfer", "final-admin"):
    sys.argv.pop(1)
    if tag == "final-admin":
        target.PREVIOUS = BASE
    if (work / "previous/engine.sha").read_text().strip() != target.PREVIOUS:
        raise ValueError("Wrong paired control")
    script = "speed.py" if tag == "final-admin" else "transfer.py"
else:
    script = "locked_final.py"
runpy.run_path(str(FINAL / script), run_name="__main__")
