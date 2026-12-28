"""Pin the candidate named in the release discussion before collecting new data."""
import json
from pathlib import Path
import subprocess
import sys
ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT.parent))
import action_data
import freeze
from evidence import must

SHA = "d4207abdd091f4b67aad7f8b9edd692af6289c0a"
BASE = "3071aa403975049a5a64cbc714c989d969875615"
BRANCH = "exp/v0.6-dominant"
HANDOFF = 8166491999
CI = (52390592135, 52390596415)
PATH = ROOT/"handoff.json"


def git(*args):
    return subprocess.check_output(["git",*args],cwd=ROOT,text=True).strip()


def verify(record):
    must(record["handoff"]["id"] == HANDOFF and record["branch"] == BRANCH and
         tuple(w["id"] for w in record["workflows"]) == CI, "Unexpected handoff")
    must(freeze.frozen(compare_git=True) == BASE, "Wrong predecessor")
    git("merge-base","--is-ancestor",BASE,SHA)
    must(record["base"] == BASE and record["delta"] == git("diff","--name-only",BASE,SHA).splitlines(),
         "Wrong change scope")
    # Use the same CI job, archive, registration and PR checks as the RC, scoped to this branch.
    original = freeze.BRANCH
    try:
        freeze.BRANCH = BRANCH
        return freeze.validate(record,SHA,compare_git=True)
    finally:
        freeze.BRANCH = original


def capture():
    must(git("ls-remote","origin","refs/heads/rc/v0.5.0").split()[0] == BASE, "RC moved")
    original = freeze.BRANCH
    try:
        freeze.BRANCH = BRANCH
        record = freeze.capture(SHA,HANDOFF,CI)
    finally:
        freeze.BRANCH = original
    record.update(base=BASE,delta=git("diff","--name-only",BASE,SHA).splitlines())
    verify(record)
    text = json.dumps(record,indent=2,sort_keys=True,allow_nan=False)+"\n"
    action_data.check_public(text)
    with PATH.open("x") as stream:
        stream.write(text)


if __name__ == "__main__":
    if sys.argv[1:] == ["--capture"]:
        capture()
    print(verify(json.loads(PATH.read_text())))
