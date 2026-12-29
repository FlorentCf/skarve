"""Check the small reproducer without site packages in an independent Python process."""
from pathlib import Path
import json
import subprocess
import sys

from contract import encode, HERE, environment, stamps

FILES=("check_release.py","smoke.py","contract.py","../check_candidate.py")


def run(work):
    cmd=[sys.executable,"-BS",HERE/"check_release.py","--json"]
    trial=subprocess.run(cmd,capture_output=True,env=environment(work),text=True,timeout=120)
    out=stamps(work,FILES)
    out["exit"]=trial.returncode
    if trial.returncode in (0,1) and trial.stdout.strip():
        out["results"]=json.loads(trial.stdout)
    else:
        line=trial.stderr.strip().splitlines()[-1:] or ["No error text"]
        out["error"]=line[0][:180].replace(str(work),"{scratch}").replace(str(HERE),"{evaluation}")
    return out


if __name__=="__main__":
    work,dest=map(Path,sys.argv[1:])
    dest.write_text(encode(run(work))+"\n")
