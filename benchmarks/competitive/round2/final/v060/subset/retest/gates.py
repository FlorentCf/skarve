"""Replay inherited controls unchanged, then enforce the new callback and layout rules."""
from pathlib import Path
import json
import sys
from revision import HERE, PREV, SHA, BASE, automatic
import review516 as old
from review516 import rec,read_json,must,ctr,prior,review060
import query_review
import wire
import span_score

rec.PUBLIC = HERE/"public"
prior.HERE = HERE
review060.automatic = automatic
must(rec.SHA==SHA and ctr.speed_review.OBJECTS==(BASE,SHA) and old.HERE==PREV, "Wrong binding")
TAGS = (*rec.GATES,"final-transfer","surface060","remote-repeat","remote-128",
        "local516","query516","spans-check")


def audit(exact=False):
    locked,extra = ctr.checks(exact)
    costs = prior.http_history(locked["baseline"]["data"])
    api,local,bindings = review060.surface(),old.local(exact),query_review.bindings()
    spans = span_score.score()
    remote = {k:wire.score(k) for k in ("remote-repeat","remote-128")}
    errors = ctr.issues(locked,extra)
    for k,item in dict(api=api,local=local,bindings=bindings,spans=spans,**remote).items():
        errors.extend(k+" "+e for e in item["errors"])
    for k in ("current","previous"):
        if local[k]["late_cache"] or local[k]["callbacks"]!=8:
            errors.append(k+" cached callback accepted a changed source")
    return dict(locked=locked,extra=extra,costs=costs,api=api,remote=remote,local=local,
                bindings=bindings,spans=spans,errors=errors)


def partial(exact=False):
    ctr.partial(exact)
    for tag,fn in [("remote-repeat",lambda:wire.score("remote-repeat")),
                   ("remote-128",lambda:wire.score("remote-128")),
                   ("surface060",review060.surface),("local516",lambda:old.local(exact)),
                   ("query516",query_review.bindings),("spans-check",span_score.score)]:
        if (rec.PUBLIC/tag/"receipt.json").exists():
            doc=fn()
            print(tag,doc["errors"],doc["current"]["late_cache"] if tag=="local516" else "")


if __name__=="__main__":
    exact = "--arrays" in sys.argv
    if "--partial" in sys.argv:
        partial(exact)
    else:
        results = audit(exact)
        print(json.dumps(dict(candidate=SHA,steps=results["locked"]["steps"]["checked"],
            counts=results["locked"]["baseline"]["counts"],profiles=len(results["costs"]),
            spans=results["spans"],local=results["local"],issues=results["errors"]),indent=2))
        sys.exit(int(bool(results["errors"])))
