"""Verify the frozen public handoff, distribution matrix and measurement receipts."""
from hashlib import sha256
import io
import json
import re
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

from candidate060 import BASE, BRANCH, CONTROL, FINAL, HANDOFF, HERE, MID, ROOT, ROUND, RUNS, SHA, START
from controls060 import controls, rec, read_json, must
from provenance_final import git, PREFIX, WORKFLOW, integrity
import freeze
import version060

PREP = "3b294a861af1572fc3f440ffc50aadc09894064c"
LAYOUT = "e73ae4dad2f7f9e3ec4f15141c54d6c4f9d27e86"
SURFACE = "d3d435d5817139a8f1906186f1c4c1fc38e45459"
REMOTE = "522a3da6f38b4f7007fa0dfef87798eee9bc3ac8"
RECHECK = "4ad8f53f6fccb34cb7db565dfe5a8d8fcb800fcb"
REPLICATE = "4d7c3aa33f53822f5a7078a07f80ded23d8386cc"
FRESH = {"fresh-unseen":REPLICATE,"fresh-known":"60b3e3e4df13a8f4fa1a429949cd359f0c6e89b2",
         "fresh-belgium":"5ea811d7390ebcd42137fc352bbe59d69cce0a83"}
LOCKED = (*controls.GATES, "final-transfer")
STACKS = ("layout-belgium", "layout-known", "layout-unseen")
TIMING = ("final-admin", *STACKS)
DRIVERS = {**dict.fromkeys(rec.LEGACY, START),
           **dict.fromkeys((*rec.REPLAY, *rec.NEW, "final-transfer"), PREP),
           "surface060": SURFACE, "remote060": REMOTE, "remote-repeat": RECHECK, **dict.fromkeys(TIMING, REMOTE), **FRESH}
FOLDER = PREFIX+"round2/final/v060/"


def distribution(workflow):
    platforms = {p+"-"+arch for p in ("macos","linux","alpine") for arch in ("arm64","x86_64")}
    platforms.add("windows-x86_64")
    expected = {group+"-"+platform for group in ("npm","prebuilt","wheel") for platform in platforms}
    expected.add("npm-engine")
    artifacts = read_json(HERE/"artifacts.json")
    must({a["name"] for a in artifacts}==expected and len(artifacts)==len({a["id"] for a in artifacts})==22 and
         all(a["head_sha"]==SHA and a["head_branch"]==BRANCH and a["run"]==RUNS[1] and
             a["size_in_bytes"]>0 and re.fullmatch("sha256:[0-9a-f]{64}",a["digest"]) for a in artifacts),
         "Missing distribution record")
    steps = read_json(HERE/"build-steps.json")
    must(len(steps)==13 and {(j["id"],j["name"],j["head_sha"],j["conclusion"]) for j in steps}==
         {(j["id"],j["name"],j["head_sha"],j["conclusion"]) for j in workflow["jobs"]},
         "Distribution jobs changed")
    for item in steps:
        key = item["name"]
        required = {"Build"}
        if key in platforms:
            if key.startswith("alpine"):
                required.add("Check the wheel on Alpine")
            else:
                required.update(["Install the wheel and check it","Python tests with the installed wheel"])
            if key.startswith("linux"):
                required.add("Check the wheel on the oldest Linux and with other versions of Python")
        elif key.startswith("npm install on "):
            required = {"Install the packages from npm and check them"}
            if "linux" in key:
                required.add("The same on Alpine")
        success = {s["name"] for s in item["steps"] if s["conclusion"]=="success"}
        must(required<=success, "Missing distribution step "+key)
    return dict(records=len(artifacts), archive_bytes_read=False, checked_platforms=len(platforms))


def platform():
    source = read_json(HERE/"handoff.json")
    must(source["handoff"]["id"] == HANDOFF and tuple(r["id"] for r in source["workflows"]) == RUNS,
         "Wrong handoff or builds")
    original = freeze.BRANCH
    try:
        freeze.BRANCH = BRANCH
        freeze.validate(source, SHA, compare_git=True)
    finally:
        freeze.BRANCH = original
    for new, old in [(SHA, MID), (MID, BASE)]:
        must(git("rev-list","--parents","-1",new).decode().split() == [new,old], "Wrong lineage")
    delta = git("diff","--name-only",BASE,SHA).decode().splitlines()
    must(len(delta)==38 and not {"src/coverage.rs","src/precise.rs","src/hierarchy.rs",
         "src/reducers.rs","src/zonal/plan.rs"}.intersection(delta), "Unexpected candidate delta")
    attempts = read_json(HERE/"ci-attempts.json")
    must([(a["id"],a["run_attempt"]) for a in attempts] ==
         [(run["id"],n) for run in source["workflows"] for n in range(1,run["run_attempt"]+1)],
         "Missing distribution history")
    unassigned, passed = [], []
    for a in attempts:
        wf, = (r for r in source["workflows"] if r["id"]==a["id"])
        must(a["head_sha"]==SHA and a["head_branch"]==BRANCH and a["event"]==wf["event"]==
             "workflow_dispatch" and a["path"]==wf["path"], "Unrelated workflow attempt")
        successes = [j for j in a["jobs"] if j["status"]=="success"]
        earlier = a["run_attempt"] < wf["run_attempt"]
        other = [j for j in a["jobs"] if j["status"]!="success"]
        must(all(j["steps"]>0 for j in successes) and all(j["steps"]==0 for j in other),
             "Unexpected CI gap")
        if earlier:
            gap, = (j for j in other if j["status"]!="skipped")
            must(a["conclusion"]=="failure" and gap["status"]=="cancelled" and gap["not_assigned"],
                 "Unexplained earlier attempt")
            unassigned.append(dict(run=a["id"], attempt=a["run_attempt"], job=gap["id"], name=gap["name"]))
        else:
            must(a["conclusion"]=="success" and {j["name"] for j in successes}==freeze.RUNNERS[a["path"]]
                 and {(j["id"],j["name"],j["status"]) for j in a["jobs"]}==
                 {(j["id"],j["name"],j["conclusion"]) for j in wf["jobs"]}, "Wrong final CI jobs")
            passed.append(len(successes))
    must(passed==[4,13] and len(unassigned)==3,"Wrong job counts")
    return dict(passed=passed, unassigned=unassigned, delta=delta, distribution=distribution(source["workflows"][1]),
                sources=source["engine"]["tracked_files"], handoff=source["handoff"]["created_at"])


def publication():
    """Re-run the unchanged audit on a clean git archive. Build no packages."""
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        root = base/"archive"
        target = base/"audit.json"
        with tarfile.open(fileobj=io.BytesIO(git("archive",SHA))) as ar:
            ar.extractall(root, filter="data")
        report = version060.inventory(root)
        script = "scripts/audit_publication.py"
        local = ROOT.parents[1]/script
        must((root/script).read_bytes()==local.read_bytes() and report==version060.inventory()
             and version060.consistent(report), "Changed manifests or publication script")
        subprocess.check_output([sys.executable, "-BS", local, "--root", root, "--output", target])
        audit = read_json(target)
        native = [x["location"] for x in audit["files"] if x["location"].lower().endswith(
            (".so",".pyd",".dll",".node",".dylib",".whl",".exe",".a",".lib"))]
        must(audit["passed"] and not audit["findings"] and not native and
             audit["scanned_locations"]==len(audit["files"])==1092, "Unclean candidate archive")
        return dict(passed=True, findings=0, native=native, locations=len(audit["files"]),
                    unique=audit["unique_contents"], report=sha256(target.read_bytes()).hexdigest(),
                    script=report["digests"][script])


def history():
    workflow = integrity()
    allowed = {PREFIX+p for p in ("public_study.sh", "public_review.py", "data/manifest.json", "README.md")}
    # The reader is live at one stable URL. Freeze all original evidence and exports.
    allowed.update(PREFIX+"round2/final/unified/"+name for name in (
        "README.md","app.js","build.py","history.js","results.js","release.js","style.css",
        "test_unified.py","test.cjs","skarve.html"))
    changes = git("diff","--name-only", START).decode().splitlines()
    must(all(p in allowed or p.startswith(FOLDER) for p in changes), "Changed prior review or engine")
    for sha, files in [(PREP, ("candidate060.py", "repeat.py")), (LAYOUT, ("PLAN.md","layout060.py")),
                       (SURFACE, ("consumer.rs","surface060.py","controls060.py","version060.py")),
                       (RECHECK, ("remote060.py","remote060.mjs","loopback060.py","RECHECK.md"))]:
        for name in files:
            must((HERE/name).read_bytes()==git("show",sha+":"+FOLDER+name), "Changed "+name)
    for name in ("replicate060.py","signals060.py","FOLLOWUP.md"):
        must((HERE/name).read_bytes()==git("show",REPLICATE+":"+FOLDER+name),"Changed repeat driver")
    for tag, rev in FRESH.items():
        name = "signals-"+tag.removeprefix("fresh-")+".json"
        must((HERE/name).read_bytes()==git("show",rev+":"+FOLDER+name),"Unpublished selection")
    return workflow


def studies(ci, partial=False):
    workflow = history()
    actual = {p.name for p in rec.PUBLIC.iterdir() if p.is_dir()}
    must(actual<=DRIVERS.keys() and (partial or DRIVERS.keys()==actual), "Unexpected or missing evidence")
    base = read_json(FINAL/"public/final-admin/receipt.json")["binaries"]["libraster_engine.so"]
    bug = read_json(ROUND/"public/round-identity/receipt.json")["binaries"]["libraster_engine.so"]
    rc = read_json(ROUND/"public/next-gate/receipt.json")["binaries"]["previous.so"]
    rows, seen = [], set()
    for tag, revision in DRIVERS.items():
        if tag not in actual:
            continue
        meta = rec.validated(tag)
        folder = rec.PUBLIC/tag
        must({p.name for p in folder.iterdir()}=={"source.json","review.json","receipt.json","probes.json"}
             and not any(p.is_symlink() for p in folder.iterdir()), "Unexpected files")
        a,b = [read_json(folder/(k+".json")) for k in ("source","review")]
        must(a["head_sha"]==revision==meta["driver"] and a["created_at"]>ci["handoff"],
             "Wrong study driver or handoff")
        for r in [a,b]:
            commit = r["head_sha"]
            if commit not in seen:
                git("merge-base","--is-ancestor",START,commit)
                git("merge-base","--is-ancestor",commit,"HEAD")
                must(git("show",commit+":"+WORKFLOW)==workflow, "Workflow changed")
                seen.add(commit)
            must(r["head_branch"]=="codex/competitive-evaluation" and r["conclusion"]=="success"
                 and r["path"]==WORKFLOW and r["run_attempt"]==1, "Unexpected dispatch")
        control = (bug if tag=="final-transfer" else rc if tag in rec.REPLAY else
                   base if tag in (*TIMING, "surface060", *FRESH) else None)
        must(meta["binaries"].get("previous.so")==control, "Wrong second engine on "+tag)
        rows.append(dict(study=tag, source=a["id"], review=b["id"], driver=revision, reader=b["head_sha"],
                         start=a["created_at"], end=a["updated_at"], checked=b["updated_at"],
                         cpu=meta["cpu_model"], library=meta["binaries"]["libraster_engine.so"],
                         cli=meta["binaries"]["skarve"], previous=control, artifact=a["artifacts"][0]["digest"],
                         receipt=sha256((folder/"receipt.json").read_bytes()).hexdigest()))
    ids = [r[k] for r in rows for k in ("source","review")]
    must(len(set(ids))==len(ids) and len({r["library"] for r in rows})==1 and
         rows[0]["library"] not in (base,bug,rc), "Duplicate VM run or inconsistent build")
    times = [r["start"] for r in rows if r["study"] in TIMING]
    if times:
        must(set(LOCKED)<=actual and min(times)>max(r["checked"] for r in rows if r["study"] in LOCKED),
             "Timings before locked review")
    indexed = {r["study"]:r for r in rows}
    for tag in FRESH.keys() & actual:
        original = indexed[tag.replace("fresh-","layout-")]
        must(original["checked"]<indexed[tag]["start"],"Missing independent review before follow-up")
    return rows


if __name__ == "__main__":
    ci = platform()
    print("Release jobs",ci["passed"], "Source audit", publication())
    print("Verified pairs",len(studies(ci, "--partial" in sys.argv)))
