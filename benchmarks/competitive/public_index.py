"""Cross-reference independent public workers, measured attempts and recovered evidence."""
from __future__ import annotations

import json
from pathlib import Path

from agreement import ROOT
from evidence import must,read_json
from public_ledger import job_info
from public_review import DIAGNOSTICS
from reproduce import CANDIDATE
from run import sha


def entry(folder,candidate):
    src,review,info=(read_json(folder/(f+".json")) for f in ("source","review","receipt"))
    header=job_info(src,review,candidate)
    name=folder.name
    must(name==info["study"]==header["study"] and info["candidate"]==candidate and
         info["run"]==src["id"] and header["receipt"]==sha(folder/"receipt.json") and
         info["driver"]==src["head_sha"] and info["attempt"]==int(src["run_attempt"]),
         "Wrong worker or engine")
    totals={"measured":0,"build":0}
    for path,group in info["files"].items():
        totals[path.split("/")[0]]+=group["records"]
    must(sum(totals.values())==header["records"] and
         ((name in DIAGNOSTICS)==("probes" in info)) and
         (totals["measured"] or "probes" in info),"Record or diagnostic mismatch")
    return dict(study=name,candidate=candidate,measurement=src["id"],review=review["id"],
                started=src["created_at"],finished=src["updated_at"],driver=src["head_sha"],
                review_driver=review["head_sha"],parts=len(review["jobs"]),
                cpu=info["cpu_model"],cpu_ids=info["cpu_ids"],kernel=info["kernel"],
                rust=info["rust"],python=info["python"],binaries=info["binaries"],
                series=info["series"],trials=totals["measured"],builds=totals["build"],
                artifact_sha256=src["artifacts"][0]["digest"],receipt_sha256=header["receipt"],
                diagnostic_sha256=info.get("probes"),receipt=str((folder/"receipt.json").relative_to(ROOT)))


def workers(data):
    revised=data.get("recheck")
    if revised:
        from recheck import WORKERS
        expected=set(WORKERS)|set(DIAGNOSTICS)
    elif data["candidate"]==CANDIDATE:
        from study import PUBLIC_STUDIES
        expected=set(PUBLIC_STUDIES)|(set(DIAGNOSTICS)-{"versions"})
    else:
        return []
    base=ROOT/"data"/("recheck" if revised else "rc")/"public"
    items={p.name:entry(p,data["candidate"]) for p in base.iterdir() if p.is_dir()}
    ids=[v[k] for v in items.values() for k in ("measurement","review")]
    must(set(items)<=expected and (data["pending"] or set(items)==expected) and len(ids)==len(set(ids)),
         "Unclaimed, duplicated or missing public worker")
    seen=set()
    for s in data["series"]:
        if "worker_receipt" not in s:
            continue
        path=Path(s["worker_receipt"])
        item=items[path.parent.name]
        must(item["receipt"]==str(path) and item["measurement"]==s["run"] and
             s["study"] in item["series"] and s["name"] not in seen and
             Path(s["source"])==path.parent/"measured"/s["name"],
             "Mixed series or worker identity")
        seen.add(s["name"])
    actual={str(Path(s["source"])) for s in data["series"] if "worker_receipt" in s}
    files={str((base/key/path).relative_to(ROOT)) for key in items for path in
           read_json(base/key/"receipt.json")["files"] if path.startswith("measured/")}
    must(actual==files and len(seen)==len(actual),"Unrepresented measured ledger")
    return [items[key] for key in sorted(items)]


def section(items):
    from reporting import table,word
    yield "# Public measurement workers"
    yield ("[Report](../COMPETITIVE_RESULTS.md) · [Machine-readable index](../data/export/public_workers.json) · "
           "[Reproduction](../REPRODUCE.md#read-or-repeat-a-full-study-on-a-fresh-public-runner)")
    yield ("Each row is one public Actions worker under the `study` protocol. "
           "Select the study for its checked files or the run number for the original workflow. "
           "The review recovers these observations without timing the engines again. "
           "Trial counts include warm-ups, exclusions and recorded unavailable slots. "
           "One session can contain many calls. Builds have their own column. "
           "A link in Checks points to a separate diagnostic ledger, outside both counts. "
           "The other replication jobs have [their own record format](../REPRODUCE.md#paired-runs-and-special-workloads).")
    rows=[]
    for r in items:
        path="../"+str(Path(r["receipt"]).parent)
        def run(k):
            number=r[k]
            return f"[{number}](https://github.com/FlorentCf/skarve/actions/runs/{number})"
        rows.append([f"[`{r['study']}`]({path})",run("measurement"),run("review"),r["parts"],
                     word(r["cpu"]),f"{r['trials']:,}",f"{r['builds']:,}",
                     f"[Checks]({path}/probes.json)" if r["diagnostic_sha256"] else "—",
                     f"[Receipt]({path}/receipt.json)"])
    yield table(["Study","Measurement","Review","Parts","Processor","Trials","Builds","Checks","Identity"],rows)
    yield ("Use the receipt’s binary hashes and archived script revisions for exact provenance. "
           "Processor names can recur on independent machines. The benchmark pairs timings only "
           "within the original measurement block. Diagnostic contrasts remain descriptive.")


def write(items,out):
    (out/"public_workers.json").write_text(json.dumps(items,sort_keys=True,allow_nan=False,indent=2)+"\n")
