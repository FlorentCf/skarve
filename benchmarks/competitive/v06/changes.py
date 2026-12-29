"""Line up decisions by workload and reader without treating hosts as paired."""
from collections import Counter, defaultdict

from contract import encode
import design as d
import ledger
import mask_review
import study
from evidence import must
from tables import COLUMN_NAMES, SCORES, grid, number


def transitions(prior,current):
    before={study.key(r):r for r in prior["decisions"]}
    after={study.key(r):r for r in current["decisions"]}
    must(len(before)==len(after)==306 and before.keys()==after.keys(),"Different claims")
    keep=("verdict","stage","ratio","simultaneous","loss_over_5","n","conflict","run")
    for key,a in before.items():
        b=after[key]
        must(a["kind"]==b["kind"] and a["boundary"]==b["boundary"],"Incompatible file boundaries")
        row=dict(zip(("case","cpus","target","rival"),key,strict=True),kind=b["kind"])
        for prefix,obs in [("prior",a),("current",b)]:
            row.update({prefix+"_"+k:obs.get(k) for k in keep})
        yield row


def movement(rows):
    external=[r for r in rows if r["kind"]=="external"]
    lines=["# How the registered decisions changed",
           "[Every matched slot](export/transitions.csv) · [3071aa4](../RECHECK.md) · "
           "[d4207ab](REGISTERED.md) · [Same-host times](PRIMARY.md)",
           "Each release has its own public host, eligibility checks and confirmation decision. "
           "The rows below count how the registered verdicts changed for the same reader and "
           "workload. An earlier loss can become inconclusive. Only a new win supports a win "
           "claim. The separate paired study measures version speed differences on the same host."]
    for target in ("skarve","skarve-skv"):
        selected=[r for r in external if r["target"]==target]
        count=Counter((r["prior_verdict"],r["current_verdict"]) for r in selected)
        must(sum(count.values())==144 and all(x in SCORES and y in SCORES for x,y in count),
             "Unclassified transition")
        data=[[start,*[count[start,end] for end in SCORES],
               sum(count[start,end] for end in SCORES)] for start in SCORES]
        data.append(["All",*[sum(count[start,end] for start in SCORES) for end in SCORES],len(selected)])
        lines.extend(["## "+COLUMN_NAMES[target]+" against external settings",
                      "Rows give the 3071aa4 decision. Columns give the d4207ab decision.",
                      grid(["3071aa4 / d4207ab",*SCORES,"All"],data)])
    signals=sorted([r for r in external if r["prior_loss_over_5"] or r["current_loss_over_5"]],
                   key=lambda r:(d.PRIMARY.index(r["case"]),r["cpus"],r["target"],r["rival"]))
    lines.extend(["## Every external loss signal in either run",
                  "Each ratio is that run’s own paired median of rival time divided by the target time. "
                  "A flag means the rival was over 5% faster. It can coexist with uncertainty. "
                  "Use the simultaneous interval to judge the evidence.",
                  grid(["Case","CPUs","Target","Rival","Prior ratio","Prior result","New ratio","New result","Flag"],
                       [[r["case"],r["cpus"],COLUMN_NAMES[r["target"]],r["rival"],
                         number(r["prior_ratio"],5),r["prior_verdict"],number(r["current_ratio"],5),
                         r["current_verdict"],"both" if r["prior_loss_over_5"] and r["current_loss_over_5"]
                         else "prior" if r["prior_loss_over_5"] else "new"] for r in signals],text=(0,2,3,5,7,8))])
    return "\n\n".join(lines)+"\n"


def exclusions(result):
    for cell in result["primary"]["cells"]:
        if not cell["eligible"]:
            yield dict(panel="registered",case=cell["case"],cpus=cell["cpus"],selection="all",
                       stage=cell["stage"],engine=cell["engine"],reason=cell["reason"],status=cell["status"],
                       counts=cell["counts"],planned=cell["planned"],run=result["primary"]["run"])
    for panel in result["panels"].values():
        for cell in panel["cells"]:
            if not cell["eligible"]:
                first=cell.get("first_failure") or {}
                yield dict(panel=cell["panel"],case=cell["case"],cpus=cell["cpus"],selection=cell["selection"],
                           stage="supplement",engine=cell["engine"],reason=first.get("reason"),
                           round=first.get("rep"),counts=cell["statuses"],planned=cell["planned"],run=cell["run"])


def eligibility(result,items):
    """Count configurations independent of the number of unpriced or conditional contrasts."""
    counts=Counter(("registered",c["stage"]) for c in result["primary"]["cells"])
    counts.update((c["panel"],"supplement") for p in result["panels"].values() for c in p["cells"])
    groups=defaultdict(Counter)
    for r in items:
        groups[r["panel"],r["stage"]][r["engine"]]+=1
    data=[]
    for key,size in counts.items():
        excluded=sum(groups[key].values())
        data.append([*key,size,size-excluded,excluded,
                     ", ".join(f"{r} ({n})" for r,n in sorted(groups[key].items())) or "—"])
    lines=["# Reader eligibility",
           "[Every excluded setting](export/exclusions.csv) · [Registered cells](export/registered-cells.csv) · "
           "[Supplemental cells](export/cells.csv) · [Answer rules](METHODS.md)",
           "A setting fixes the workload, CPU budget, band selection, reader and stage. "
           "One failed call, including warm-up, removes it from all comparisons in that block. "
           "A different area definition is also ineligible. A single setting can affect several "
           "comparisons. The conditional replication includes all settings in each selected workload, "
           "even though only the triggered pairs can supply a new decision.",
           grid(["Panel","Stage","Settings","Eligible","Excluded","Excluded readers"],data,text=(0,1,5)),
           "## What went wrong",
           "The summaries below show the first reason for each group. The CSV retains the exact "
           "reason and status counts per setting. The two terra adapters implement different area "
           "definitions on a geographic grid. The original terra is excluded even when it happens "
           "to agree. The planar adapter is checked on its own answers."]
    if "unseen" in result["panels"]:
        masks=mask_review.score()
        failed=Counter(r["panel"] for r in items if r["panel"] in d.BANDS and r["engine"]=="cogzilla"
                       and r["selection"]=="spread" and "KeyError" in str(r["reason"]))
        reason=", ".join(f"{p} ({v})" for p,v in sorted(failed.items()))
        lines.extend(["### Int16 mask on the unseen stack",
            "The first mismatch on each affected request is the sum for the inner rectangle. "
            "An [integer reconstruction](mask_review.py) gives an area of 235,994 pixel equivalents "
            "and a valid area of 222,112. The first requested band is 1 for all or first and 9 for "
            "last or spread. Each of the 448 original answers from the four readers below, including "
            "warm-ups, has the first discrepancy predicted by this table.",
            grid(["First band","Correct with mask","All pixels","All pixels as Float32"],
                 [[r[k] for k in ("band","masked","unmasked","float32")] for r in masks],text=()),
            "The exact-raster, Terrio and terra-grid results agree with the all-pixels column. "
            "The exactextractr result agrees with that sum rounded to Float32. This is consistent "
            "with omitting the mask in these configurations. It does not identify which layer in "
            "a reader or binding was responsible. The exact-feature and GDAL paths passed. "
            "All 32 failed settings stay excluded.",
            "### Cogzilla selection adapter",
            "The first spread adapter assumed source-band column names for a nonconsecutive request. "
            f"Missing column names prevented verification in {sum(failed.values())} settings across {reason}. "
            "The [separate recheck](COLUMNS.md) tested both naming conventions and one band per "
            "call. The original naming failures are benchmark limitations and remain in this table. "
            "A different block limit affects native satellite requests. The "
            "[partitioned worker](BLOCKS.md) pays for splitting and merging them separately."])
    details=defaultdict(list)
    for r in items:
        details[r["panel"],r["stage"],r["engine"]].append(r)
    for (panel,phase,reader),group in sorted(details.items()):
        r=group[0]
        msg=encode(r["reason"]) if isinstance(r["reason"],(list,dict)) else str(r["reason"])
        names=sorted({x["case"] for x in group})
        lines.extend([f"### {reader} in {panel} ({phase})",
                      f"{len(group)} settings across {', '.join(names)}. "
                      f"First observation on {r['case']} with {r['cpus']} CPU{'s' if r['cpus']!=1 else ''} "
                      f"and selection {r['selection']}.",
                      "```text\n"+msg.replace("```","'")[:450]+"\n```"])
    return "\n\n".join(lines)+"\n"


def write(dest,result):
    old=ledger.registered(ledger.BASE)
    rows=list(transitions(old,result["primary"]))
    rejected=list(exclusions(result))
    export=dest/"export"
    (export/"transitions.csv").write_text(ledger.csv_text(rows,("case","cpus","target","rival","kind",
            "prior_verdict","current_verdict","prior_ratio","current_ratio")))
    (export/"exclusions.csv").write_text(ledger.csv_text(rejected,("panel","stage","case","selection","cpus",
            "engine","reason","run")))
    (dest/"CHANGES.md").write_text(movement(rows))
    (dest/"ELIGIBILITY.md").write_text(eligibility(result,rejected))
    return dict(transitions=len(rows),excluded_settings=len(rejected))
