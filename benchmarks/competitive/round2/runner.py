"""Public runner for the additional independent round-two controls."""
from hashlib import sha256
import json
import os
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE.parent/"v06")]
from round2.handoff import SHA


def sha(path):
    return sha256(path.read_bytes()).hexdigest()


def measure(work, dest, files, run):
    lib = work/"engine/target/release/libraster_engine.so"
    if (work/"engine.sha").read_text().strip()!=SHA or os.environ["SKARVE_LIBRARY"]!=str(lib):
        raise RuntimeError("Unidentified engine")
    out = dict(sha=SHA, library=sha(lib), files={k:sha(HERE/k) for k in ("runner.py",*files)})
    out["results"] = run(work)
    dest.write_text(json.dumps(out, separators=(",",":"), allow_nan=False)+"\n")
