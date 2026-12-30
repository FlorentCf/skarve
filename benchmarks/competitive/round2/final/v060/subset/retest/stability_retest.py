"""Test reproducibility of the original long-lived reader comparisons without rescoring them."""
from hashlib import sha256
from unittest.mock import patch

from revision import HERE
from gates import must, read_json, rec
from receipts import git, PATH, PREFIX, WORKFLOW, PROTOCOL
from paired import layout, key, entry
from tables_retest import label, pct, interval, run, table, finish
import diagnostic060

PLAN = "f7e98ddc0e10246efafc911b1a85e63cffd6c812"


def first_failure(record):
    return record["result"]=="loss" and (record["reference"]==record["target"] or (
        record["target"]=="band256" and record["reference"]=="rc-skv"))


def annotate(index, rows, losses):
    """The original gate has separate force even when the main repeat disagrees."""
    initial = {key(entry(t)) for t in rows if first_failure(t)}
    for r in index:
        r["first_blocks"] = key(r) in initial
        r["repeat_blocks"] = r["blocks"]
        r["blocks"] = r["first_blocks"] or r["repeat_blocks"]
    losses["first_blocking"] = len(initial)
    losses["repeat_blocking"] = losses["blocking_comparisons"]
    losses["blocking_comparisons"] = sum(r["blocks"] for r in index)
    must(sum(r["first_blocks"] for r in index)==len(initial),"Missing initial flag")


def validate(variant, panel, original):
    tag = "layout-"+panel
    folder = HERE/"stability"/variant/tag
    must({p.name for p in folder.iterdir()}=={"source.json","review.json","receipt.json","probes.json"} and
         all(p.is_file() and not p.is_symlink() for p in folder.iterdir()),"Missing study files")
    main, review = [read_json(folder/(k+".json")) for k in ("source","review")]
    with patch.object(rec,"PUBLIC",folder.parent):
        meta = rec.validated(tag)
        data = layout.panel_score(panel)
        readers,_ = diagnostic060.describe(panel,data["builds"])
    driver = meta["driver"]
    must(git("show",PLAN+":"+PATH+"STABILITY.md")== (HERE/"STABILITY.md").read_bytes(),
         "Registration changed")
    for job in (main,review):
        head = job["head_sha"]
        git("merge-base","--is-ancestor",PLAN,head)
        git("merge-base","--is-ancestor",head,"HEAD")
        must(job["head_branch"]=="codex/competitive-evaluation" and job["conclusion"]=="success" and
             job["path"]==WORKFLOW and job["run_attempt"]==1 and
             git("show",head+":"+WORKFLOW)==git("show",PROTOCOL+":"+WORKFLOW),"Unexpected workflow")
    for filename in ("public_study.sh","public_review.py"):
        must(git("show",driver+":"+PREFIX+filename)==git("show",PROTOCOL+":"+PREFIX+filename),
             "Different study driver")
    binary = meta["binaries"]
    must(main["head_sha"]==driver and data["source"]==main["id"] and
         (binary["libraster_engine.so"],binary["previous.so"],binary["skarve"])==
         (original["library"],original["previous"],original["cli"]) and
         original["checked"]<main["created_at"] and main["updated_at"]<=review["created_at"],
         "Wrong binary, study or order")
    job = dict(study=tag,variant=variant,folder=str(folder.relative_to(HERE)),source=main["id"],
               review=review["id"],driver=driver,reader=review["head_sha"],cpu=meta["cpu_model"],
               library=original["library"],previous=original["previous"],cli=original["cli"],
               start=main["created_at"],end=main["updated_at"],checked=review["updated_at"],
               artifact=main["artifacts"][0]["digest"],receipt=sha256((folder/"receipt.json").read_bytes()).hexdigest())
    return job,data,readers


def score(jobs, cells, direct, readers):
    cases = {key(entry(r)) for r in cells if first_failure(r)}
    panels = sorted({r["panel"] for r in cells if first_failure(r)})
    must(panels and {p.name for p in (HERE/"stability").iterdir()}=={"a","b"},"Unexpected follow-up")
    runs = []
    observed = {}
    def attach(job,raw,data):
        lookup = {(r["case"],r["shape"],r["cpus"],r["method"]):r for r in data}
        times = []
        for t in raw:
            item = entry(t)
            k = key(item)
            line = dict(panel=t["panel"],**item,run=job["source"],worker=job.get("variant","first"),
                        original_gate=k in cases,current_ms=t["default_ms"],reference_ms=t["reference_ms"],
                        ratio=t["ratio"],lower=t["lower"],upper=t["upper"],change_pct=t["change_pct"],
                        result=t["result"],slower_5=t["slower_5"])
            for side in ("current","reference"):
                r = lookup[(*k[:3],item["method" if side=="current" else "reference"])]
                for field in ("cpu_ms","logical_read","physical_read","physical_reads"):
                    line[side+"_"+field] = r[field]
            times.append(line)
        must(len(times)==len(set(map(key,times)))==144,"Missing diagnostic contrast")
        return times
    result = []
    for panel in panels:
        original, = (job for job in jobs if job["study"]=="layout-"+panel)
        result += attach(original,[t for t in cells+direct if t["panel"]==panel],readers)
        for variant in ("a","b"):
            must({p.name for p in (HERE/"stability"/variant).iterdir()}=={"layout-"+n for n in panels},
                 "Unexpected diagnostic panel")
            job,data,stats = validate(variant,panel,original)
            runs.append(job)
            result += attach(job,data["cells"]+data["direct"],stats)
    all_ids = [r[k] for r in jobs+runs for k in ("source","review")]
    must(len(set(all_ids))==len(all_ids),"Reused a worker")
    for r in result:
        observed.setdefault(key(r),[]).append(r)
    must(all(len(records)==3 for records in observed.values()),"Unpaired panel")
    return dict(panels=panels,original=len(cases),runs=len(runs),extra_contrasts=144*len(runs),
                again_both=sum(all(r["result"]=="loss" for r in observed[k]) for k in cases),
                again_once=sum(sum(r["result"]=="loss" for r in observed[k])==2 for k in cases)),runs,result


def report(summary,runs,records,signals):
    flagged = [r for r in records if r["original_gate"]]
    relevant = {key(r) for r in flagged}
    repeats = [r for r in signals if key(r) in relevant]
    must(len(repeats)==summary["original"] and len(flagged)==3*len(repeats),"Missing fresh counterpart")
    must(summary["original"]==1 and not summary["again_both"] and not summary["again_once"]
         and len(flagged)==3 and repeats[0]["result"]=="equivalent"
         and all(r["result"]=="equivalent" for r in flagged if r["worker"]!="first") and
         key(repeats[0])==("byte","spread",1,"default","band256"),"Reassess the diagnostic conclusion")
    lines = ["# Did the initial layout failure repeat?","",
             "[Registration](STABILITY.md) · [Decision](README.md) · [Every contrast](stability.csv) · "
             "[Public receipts](stability-runs.json) · [Full loss ledger](LOSSES.md)","",
             "The byte spread query failed the first-pass layout check on one CPU. Neither additional "
             "worker reproduced the loss. The 21 fresh process pairs also showed equivalence. The original "
             "result still counts under the registered rule. These repeats give no reason to change the "
             "selector for this query.","",
             "## Same clock on two more public workers","",
             "Each row uses 61 matched rounds on one pair of persistent processes. The default comes first "
             "in the time, CPU and logical read columns. The right-hand timing is the named opponent. "
             "Both run the same engine when the opponent is a fixed layout. Positive changes mean slower.",""]
    def rows(items):
        return table(["Query","Opponent","Worker","Default ms","Other ms","Time change","Limits","Result",
                      "CPU ms","Logical bytes"],
             [[label(r),r["reference"],run(r["run"]),f'{r["current_ms"]:.6f}',f'{r["reference_ms"]:.6f}',
               pct(r["change_pct"]),interval(r),r["result"],
               f'{r["current_cpu_ms"]:.5f} / {r["reference_cpu_ms"]:.5f}',
               f'{r["current_logical_read"]} / {r["reference_logical_read"]}'] for r in items])
    lines+=rows(sorted(flagged,key=lambda r:(label(r),r["run"])))
    lines+=["","## Independently scheduled main repeat","",
            "The main repeat uses the median of nine paired ratios per launch on 21 process pairs. "
            "These intervals adjust for the full main selection. The purpose is to test sensitivity to process restarts.",""]
    lines+=table(["Query","Opponent","Worker","Default ms","Other ms","Change","Limits","Result"],
             [[label(r),r["reference"],run(r["run"]),f'{r["current_ms"]:.6f}',f'{r["reference_ms"]:.6f}',
               pct(r["change_pct"]),interval(r),r["result"]] for r in repeats])
    lines+=["","## Diagnostic records",""]
    lines+=table(["Study","Worker","Measurement","Review","Processor","Win / equivalent / uncertain / loss"],
           [[f'[{r["study"]}]({r["folder"]})',r["variant"].upper(),run(r["source"]),run(r["review"]),r["cpu"],
             " / ".join(str(sum(t["result"]==tag and t["run"]==r["source"] for t in records))
                        for tag in ("win","equivalent","inconclusive","loss"))] for r in runs])
    extras = [t for t in records if t["worker"]!="first" and t["result"]=="loss" and not t["original_gate"]]
    lines+=["","## All other losses on the diagnostic workers","",
            "Each worker used the full 144 comparisons for its panel. The historical intervals adjust for "
            "360 SKV or 72 Direct comparisons. All point estimates, including uncertain slowdowns, are in "
            "[the diagnostic ledger](stability.csv). These post-selection studies are separate from the main ledger.",""]
    lines+=rows(extras) if extras else ["None."]
    return finish(lines)
