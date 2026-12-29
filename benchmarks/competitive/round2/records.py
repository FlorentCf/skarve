"""Read-only round-two inputs. Use only complete public records for this candidate."""
import json
from pathlib import Path
import subprocess

from locked import ARCHIVED, contract, ROOT
from round2.handoff import SHA, RC
from evidence import must, read_json
import public_ledger
import gate_review
import legacy_checks

HERE = Path(__file__).resolve().parent
PUBLIC = HERE/"public"
LEGACY = legacy_checks.ADVERSARIAL
REPLAY = ("next-gate","next-depth","next-extent","next-metadata","next-smoke")
NEW = ("round-identity","round-step","round-orthogonal")
GATES = (*LEGACY,*REPLAY,*NEW)
TIMED = ("family","next-fixed","next-arrivals","round-admin")


def validated(tag):
    folder = PUBLIC/tag
    meta = public_ledger.validate(folder,SHA)
    must(meta["study"]==tag and meta["candidate"]==SHA and meta["cpu_ids"]==[0,1,2,3],
         "Unexpected job or CPU allocation")
    return meta


def read_files(tag, parent, *, original=False):
    meta = validated(tag)
    raw = read_json(PUBLIC/tag/"probes.json")
    must(raw["sha"]==SHA and raw["files"], "Wrong measurement target")
    if original:
        old = read_json(ARCHIVED/"public"/tag/"probes.json")
        must(raw["files"]==old["files"] and raw["seed"]==old["seed"]==contract.SEED and
             raw["base"]==old["base"]==RC and raw["binaries"]=={
                 RC:meta["binaries"]["previous.so"], SHA:meta["binaries"]["libraster_engine.so"]},
             "Changed driver, seed, binary or backward-read control")
    else:
        must(raw["library"]==meta["binaries"]["libraster_engine.so"], "Wrong shared library")
    paths=[]
    for f,expected in raw["files"].items():
        path = (parent/f).resolve()
        must(path.is_relative_to(ROOT) and contract.digest(path.read_bytes())==expected,
             "Unexpected driver digest "+f)
        paths.append(str(path))
    must(not subprocess.check_output(["git","diff","--name-only",meta["driver"],"--",*paths],cwd=ROOT),
         "Driver changed since run")
    return meta,raw


def archived(tag):
    return read_files(tag,ARCHIVED,original=True)


def extra(tag):
    return read_files(tag,HERE)


def legacy(arrays=False):
    return {k:legacy_checks.summarize(k,PUBLIC/k,SHA,arrays) for k in LEGACY}


def strict(checked,key,table,expected,*,disk=False,exact=False):
    # No positional-only exception. Every loaded named table needs real IDs.
    original_cross(checked,key,table,expected,disk=False,exact=exact)


# Route the archived scoring functions to the new receipts before importing
# the individual scorers. Their CLI and original archived records are unchanged.
original_cross = gate_review.cross
gate_review.authenticate = archived
gate_review.cross = strict
