"""Replay the preceding review at the release SHA, preserving the failing control."""
import json
import sys

from candidate060 import HERE, SHA, BASE, CONTROL, bind

target = bind()
import controls
from controls import rec, must, read_json
import transfer_review

rec.PUBLIC = HERE/"public"
target.PREVIOUS = BASE
import speed_review
import replay as previous

must(transfer_review.PREVIOUS == controls.PREVIOUS == CONTROL and
     speed_review.OBJECTS == (BASE, SHA) and rec.SHA == SHA, "Wrong release substitutions")


def checks(arrays=False):
    locked = controls.score(arrays)
    extra = transfer_review.score()
    return locked, extra


def issues(locked, extra):
    found = locked["issues"][:]
    if extra["geometry"]["issues"]:
        found.append("Additional support geometry")
    for entry in extra["nodes"]:
        found.extend(entry["version"]+" "+issue for issue in entry["issues"])
    return found


def partial(arrays=False):
    for tag in rec.LEGACY:
        if (rec.PUBLIC/tag/"receipt.json").exists():
            result = rec.legacy_checks.summarize(tag, rec.PUBLIC/tag, SHA, arrays)
            print(tag, str(result.get("passes", [result])[0])[:220])
    for tag, fn in [("round-identity", controls.keys), ("round-step", controls.step),
                    ("round-orthogonal", controls.gate_audit.blocks),
                    ("next-smoke", controls.gs.standalone), ("final-transfer", transfer_review.score)]:
        if (rec.PUBLIC/tag/"receipt.json").exists():
            print(tag, str(fn())[:370])


if __name__ == "__main__":
    arrays = "--arrays" in sys.argv
    if "--partial" in sys.argv:
        partial(arrays)
    elif "--admin" in sys.argv:
        print(json.dumps(speed_review.score()[0]["results"], indent=2))
    else:
        locked, extra = checks(arrays)
        found = issues(locked, extra)
        print(json.dumps(dict(candidate=SHA, counts=locked["baseline"]["counts"],
                              rows=locked["steps"]["checked"], issues=found), indent=2))
        sys.exit(int(bool(found)))
