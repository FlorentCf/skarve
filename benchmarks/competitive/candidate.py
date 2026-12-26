"""Verify the assessed source and optional local products. Report later engine changes without retagging evidence."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import subprocess

from agreement import ROOT
from evidence import must, read_json
from reproduce import CANDIDATE, REPO, check_revision
from run import sha

TREE = "ccfaf895dd0674da827645a9e5663099bee4a121"
FROZEN = "2f106f3738526b51fe4cb2eb767e5907008063b7"
INPUTS = ("Cargo.toml","Cargo.lock","build.rs","src","bindings","third_party","native","rust-toolchain.toml","include")
TRACKED_DIGEST = "ad369169091f97c614c955e671987628962712f50e1868e236ca4e16b76abd25"
LOCKS = ("BENCHMARK_METHODOLOGY.md","holdout.json","sources.json","registration.json","prepare.py")
PRODUCTS = read_json(ROOT/"env/local.json")


def git(*args):
    return subprocess.check_output(["git",*args],cwd=REPO)


def inventory(raw, source=None):
    """Match the paths and byte contents of each Git object, irrespective of timestamp."""
    must(raw.endswith(b"\0") and hashlib.sha256(raw).hexdigest()==TRACKED_DIGEST, "Engine inventory changed")
    entries = raw[:-1].split(b"\0")
    for record in entries:
        fields,path = record.split(b"\t",1)
        mode,kind,oid = fields.split()
        must(kind==b"blob" and mode in (b"100644",b"100755"),"Unexpected source object")
        if source is not None:
            file = source/path.decode()
            must(file.is_file() and not file.is_symlink(), f"Missing or replaced file {path!r}")
            body = file.read_bytes()
            # This is Git's blob identifier, used to compare against the object database.
            actual = hashlib.sha1(f"blob {len(body)}\0".encode()+body).hexdigest()
            must(actual==oid.decode(), f"Unexpected content {path!r}")
    return len(entries)


def verify(source=None, library=None, binary=None):
    must(PRODUCTS["engine"]==CANDIDATE, "Different product manifest")
    tree = git("rev-parse",CANDIDATE+"^{tree}").decode().strip()
    must(tree==TREE, "Unrecognized tree")
    count = inventory(git("ls-tree","-rz",CANDIDATE,"--",*INPUTS),source)
    for name in LOCKS:
        original = git("show",f"{FROZEN}:benchmarks/competitive/{name}")
        must(original==(ROOT/name).read_bytes(), f"Registration changed in {name}")
    receipt = dict(commit=CANDIDATE, tree=tree, tracked_files=count, git_listing_sha256=TRACKED_DIGEST,
                   registration_commit=FROZEN, verified_locks=list(LOCKS), archive_compared=source is not None)
    for key,file in [("libraster_engine.so",library),("skarve",binary)]:
        if file:
            must(sha(file)==PRODUCTS["local_artifacts"][key], f"Unrecognized local {key}")
            receipt[key]=sha(file)
    return receipt


def changes(revision):
    """Keep unknown paths visible. A clean list is not proof of performance portability."""
    check_revision(revision)
    must(git("cat-file","-t",revision).strip()==b"commit", "Expected a commit")
    delta = git("diff","--name-only","--no-renames","-z",CANDIDATE,revision,"--").decode().split("\0")
    changed = [p for p in delta if p]
    affected = [p for p in changed if p.split("/",1)[0] in INPUTS]
    return dict(compared_with=revision, same_commit=revision==CANDIDATE,
                measured_source_changes=affected, review_other_paths=[p for p in changed if p not in affected])


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--against",help="Full local commit ID for a newer candidate")
    p.add_argument("--source",type=Path,help="Extracted candidate archive, not the benchmark checkout")
    p.add_argument("--library",type=Path,help="Original local measured library")
    p.add_argument("--binary",type=Path,help="Original local measured executable")
    a=p.parse_args()
    receipt=verify(a.source,a.library,a.binary)
    if a.against:
        receipt.update(changes(a.against))
    print(json.dumps(receipt,indent=2))
