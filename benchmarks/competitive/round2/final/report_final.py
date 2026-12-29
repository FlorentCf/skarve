"""Public run index and independent decision, rendered from verified results."""
from controls import must
from schedule import PATHS
from target import SHA, PREVIOUS, COMMENT

PROJECT="https://github.com/FlorentCf/skarve"
NAMES={"direct":"Direct TIFF","auto":"Existing auto SKV","plan":"ZonalPlan build + 4 calls"}


def job(number,attempt=None):
    return f"{PROJECT}/actions/runs/{number}"+(f"/attempts/{attempt}" if attempt else "")


def index(jobs,state):
    out=["# Public evidence for c49fa75","",
         "[Decision](README.md) · [Reproduce](METHODS.md) · [All hashes and timestamps](runs.json) · [Handoff](handoff.json)","",
         "Each row links the raw records, original public study and independent",
         "public readback. The driver column identifies the evaluation code.",
         f"Every study tested [`{SHA}`]({PROJECT}/commit/{SHA}).","",
         "| Records | Study | Readback | Driver | Processor |",
         "|---|---:|---:|---|---|"]
    for row in jobs:
        s,a,b,d=[row[k] for k in ("study","source","review","driver")]
        out.append(f"| [{s}](public/{s}) | [{a}]({job(a)}) | [{b}]({job(b)}) | "
                   f"[`{d[:7]}`]({PROJECT}/commit/{d}) | {row['cpu']} |")
    last=max(e["checked"] for e in jobs[:-1])
    out.extend(["","The first fourteen rows are correctness checks. The final row contains",
        "the paired one-CPU measurements. All runs used the standard public",
        "Ubuntu 24.04 job. The last correctness readback finished at",
        f"`{last}`. The timing study was dispatched at `{jobs[-1]['start']}`.","",
        "All studies recorded the same candidate shared-library SHA-256",
        f"`{state['library']}`. The last two also built the shared",
        f"library of [`23155a0`]({PROJECT}/commit/{PREVIOUS}) with SHA-256",
        f"`{jobs[-1]['previous']}`. The earlier experimental controls",
        "keep `3071aa4` for backward reads. The CLI has",
        f"{len(state['cli_builds'])} distinct executable hashes, recorded per worker. The",
        "paired Python calls use the live shared-library mappings.","",
        "## Release jobs","","| Workflow | Attempt | Successful required jobs | Status |",
        "|---|---:|---:|---|"])
    for w in state["release"]["checks"]:
        name=w["workflow"].rsplit("/",1)[1]
        link=job(w["run"],w["attempt"])
        out.append(f"| [{name}]({link}) | {w['attempt']} | {w['passed']}/{w['required']} | "
                   f"{w['conclusion'] or 'pending'} |")
        if w["missing"]:
            out.append(f"| Missing | | | {', '.join(w['missing'])} |")
    for w in state["release"]["checks"]:
        for item in w["unassigned"]:
            url=job(w["run"])+"/job/"+str(item["id"])
            out+=["",f"GitHub cancelled [{item['name']}]({url}) at `{item['completed_at']}` after",
                  "failing to assign a hosted runner. Zero steps ran. The",
                  "[workflow record](handoff.json) includes the capacity notice."]
    out+=["","The [earlier queue records](queue.json) contain "
          f"{len(state['earlier_unassigned'])} unassigned macOS jobs",
          "across the two workflows. Each ended with zero steps. The macOS wheel",
          "was unassigned on distribution attempts 1–3, so GitHub skipped their",
          "dependent npm installs. The wheel passed on attempt 4. Only the",
          "[macOS ARM install](https://github.com/FlorentCf/skarve/actions/runs/52555885335/job/162736456748)",
          "then timed out waiting for a runner. Subsequent attempts retained the",
          "other twelve successful distribution checks on the identical source.",
          "The count uses the latest result for each job, once."]
    return "\n".join(out)+"\n"


def decision_text(state):
    changes=[v["change_percent"] for v in state["admin"]["results"].values()]
    change=f"{min(changes):.2f}% to {max(changes):.2f}%"
    if state["verdict"]=="GO":
        return ("**GO** for this frozen candidate. Both release blockers cleared. "
                "All 17 required platform and distribution jobs passed. "
                f"The three admin paths took {change} longer on one CPU, "
                "within the prespecified 5% margin.")
    if state["issues"]==["Incomplete cross-platform validation"]:
        missing=[name for item in state["release"]["checks"] for name in item["missing"]]
        count=state["ci_passed"]
        names=", ".join(f"`{name}`" for name in missing)
        unassigned=[j for item in state["release"]["checks"] for j in item["unassigned"]]
        reason=(f"GitHub assigned no runner to {names}. Zero steps ran. "
                "Rerun the missing [install check](RUNS.md#release-jobs) on this same SHA before release."
                if len(unassigned)==len(missing)==1 else
                f"The remaining [distribution checks](RUNS.md#release-jobs) need successful results on this SHA — {names}.")
        return (f"**HOLD for release.** {count}/17 required jobs passed. "+reason+
                "\n\n**The independent gates passed.** Both blockers cleared. "
                f"The three admin paths took {change} longer on one CPU, "
                "within the prespecified 5% margin.")
    return "**HOLD.** " + ". ".join(state["issues"])+"."


def admin(timing,cpu):
    results=timing["results"]
    out=["## Rwanda admin · one CPU","",
        f"One standard public worker ({cpu}) ran both revisions on CPU 0.",
        "Each method had one warm-up and 61 measured adjacent pairs on the same 416 areas.",
        "The ratio is the median of 23155a0 time divided by c49fa75 time within each pair.",
        "Positive time change means slower. The separate time columns are marginal medians.","",
        "![Every interval lies above zero and below a 5% slowdown](admin.svg)","",
        "| Method | 23155a0 ms | c49fa75 ms | Paired ratio | Simultaneous limits | Time change | Decision |",
        "|---|---:|---:|---:|---:|---:|---|"]
    for key in PATHS:
        r=results[key]
        out.append(f"| {NAMES[key]} | {r['previous_ms']:.6f} | {r['candidate_ms']:.6f} | "
                   f"{r['ratio']:.6f} | {r['lower']:.6f}–{r['upper']:.6f} | "
                   f"{r['change_percent']:+.2f}% | {r['verdict']} |")
    if all(r["upper"]<1 and r["excludes_over_5"] for r in results.values()):
        out+=["","**All three paths slowed down on this worker.** Every interval is below 1",
              "and inside the equivalence margin. Both starting orders favor the parent",
              "on each path. The largest upper bound on the time increase is "
              f"{max(r['change_upper'] for r in results.values()):.2f}%."]
        must(all(max(r["order_medians"].values())<1 for r in results.values()),
             "Changed order sensitivity")
    out+=["","The sign limits use ranks 21 and 41 with 5% family error over the three paths.",
          "A lower limit above 20/21 excludes a regression larger than 5%. An interval",
          "inside [20/21, 1.05] establishes equivalence at that margin. These checks",
          "cannot demonstrate zero overhead or establish performance on other machines.",""]
    eq=sum(v["identical"] for v in results.values())
    out+= [f"**Answers.** The audit checked {timing['slots']} timed outputs including warm-ups",
           f"and {timing['fields']:,} sums. {eq}/186 pairs returned identical ordered tables.",
           f"The largest scaled difference from the independent reference was {timing['max_scaled']:.3g}.",
           f"{sum(timing['matches_archive'].values())}/3 methods also matched the earlier answer hashes.","",
           "**Cost boundaries.** The plan total includes construction, four full TIFF",
           "applications and close. Prefixes below include construction through each output.",
           "The SKV conversion column is the median of three separate builds in milliseconds.","",
           "| Revision | Plan build ms | Through 1 | Through 2 | Through 3 | Through 4 | Retained bytes | SKV build ms |",
           "|---|---:|---:|---:|---:|---:|---:|---:|"]
    conversions=timing["conversions"]
    for rev in (PREVIOUS,SHA):
        plan=timing["plan"][rev]
        prefix=" | ".join(f"{n:.6f}" for n in plan["through_ms"])
        out.append(f"| `{rev[:7]}` | {plan['build_ms']:.6f} | {prefix} | {plan['bytes']:,} | "
                   f"{conversions['ms'][rev]:.6f} |")
    parts=timing["plan_components"]
    out+=["","The paired median difference in plan construction was "
          f"{parts['construction']['delta_ms']:+.3f} ms",
          f"({parts['construction']['change_percent']:+.2f}%). The rest of the trajectory differed by "
          f"{parts['rest']['delta_ms']:+.3f} ms",
          f"({parts['rest']['change_percent']:+.2f}%). The additional time was concentrated in construction.",
          "These component medians are descriptive and need not sum to the total.",
          "This revision comparison cannot isolate the cost of a specific code change."]
    out+=["",f"Every SKV was {conversions['bytes']:,} bytes with the same logical digest and",
          "`byte_delta_v1` predictor. Generation IDs vary by construction.",
          "The timed SKV paths use existing files. [All pairs](pairs.csv) include the starting",
          "revision and warm-up flag. [The summary](summary.json) includes the medians by",
          "starting revision and every build time. [Raw timing records](public/final-admin/probes.json)"]
    return "\n".join(out)


def verdict(jobs,state,checks):
    # This narrative describes the verified gate observations for this object.
    # Refuse to reuse it if any of the key observations differ.
    keys,steps=checks["keys"],checks["steps"]
    extra=state["extra"]
    nodes=extra["nodes"]
    must(not checks["issues"] and not extra["geometry"]["issues"] and
         all(not x["issues"] and x["ids"]==16 and x["bigints"]==11 and x["js_tables"]==14
             and x["exports"]==23 and x["python_reads"]==6 and x["refusals"]==7 for x in nodes)
         and len(keys["same_payload"])==6 and keys["ceiling"]==[3132] and
         keys["node_unique"]==6 and steps["exact_clips"]==432,"Unexpected gate observations")
    versions=" and ".join(x["version"] for x in nodes)
    return f"""# Independent release decision for c49fa75

{decision_text(state)}

[Carbon’s handoff]({PROJECT}/pull/20#issuecomment-{COMMENT}) · [Test plan](PLAN.md) · [Public runs and release jobs](RUNS.md) · [Replay](METHODS.md) · [Summary](summary.json)

Candidate [`{SHA}`]({PROJECT}/commit/{SHA}) on `exp/v0.6-round2`. The comparison uses its immediate parent [`23155a0`](../README.md).

## Both blockers cleared

**[Local support](public/round-step).** [check_step.py](../check_step.py) exited 0.
All 9,504 rows passed. Exactly the [528 previously wrong rows](../export/step-failures.csv)
changed. Every corrected value equals its original expectation, and the other 8,976
rows agree with the parent. At five ULPs the distant step over NoData now preserves
the masked maximum of 8192 and the median of 8192 in the rank fixture.
All 432 rational clips and 22 paths per geometry agree. The additional
[stepped and sloped rings](public/final-transfer) passed 15,840 rows from
720 geometries, including both windings and all four orientations.

**[SKZP v2 identity](public/round-identity).** [check_keys.py](../check_keys.py)
exited 0 on the earlier Python files. Node returned six distinct BigInts in
records and columns. `9007199254740992` and `9007199254740993` still have
separate sums of 16 and 18. All six regenerated Python fixtures were byte
identical to their archived versions. All 40 Python/native and 14 Node budget
outcomes passed, including the 3,132-byte Python admission boundary. Damage,
unsupported version and oversized-session checks passed, followed by a good retry.

**[Cross-binding extension](public/final-transfer/probes.json).** The parent
reproduced both small failures on the same worker. Node {versions} each
preserved 16 mixed keys, including five safe Numbers and eleven BigInts.
Each runtime passed 14 record or column views, 23 exports and six Python
reloads. Nested values, decimal strings, Map and Set identities survived.
Inline, GeoJSON and Python inputs produced identical saved plans. Each Node
version rejected four out-of-range integers and three damaged or unsupported
files, then successfully loaded the original.

## Locked controls

| Check | Verified result |
|---|---|
| [Multi-block orthogonal](public/round-orthogonal) | 132,480 rows across 360 queries and 368 zones passed. Integer and GEOS areas agree. Plans with 63, 30, 6 and 1 tiles were byte-stable at one and four threads for each shape. |
| [check_release.py](public/next-smoke) and [check_candidate.py](public/probes) | Both exited 0. Each translated origin passed all 288 rows. Both CLI passes reported zero failures. |
| [Contacts and ties](public/next-gate) | All 26,100 contact rows and 14,112 rank and class rows passed, including the 4, 5, 22 and 23 ULP controls. |
| [Padding](public/next-depth) and [far endpoints](public/next-extent) | All 7,800 rows passed across the four directions. The 48 geographic-area and 24 projection rows passed. |
| [Changing layers](public/next-gate) and [multi-chunk](public/next-depth) | All 1,352 changing-layer and 3,240 multi-chunk rows passed, including disk IDs. |
| [Affine](public/affine) and [partitions](public/partitions) | All 18,144 affine rows agreed. Per pass, 2,880 merges agreed including the 512 × 512 diamond, with 120 incomplete and 120 duplicate controls. |
| [Ranks, weights and TIFF](public/challenge) | Per pass, 408 rows each for geometry and weights, 320 typed windows, 34,987,546 sample positions and 6,336 table rows passed. |
| [LZW prefixes, masks and packed samples](public/prefixes) | Per pass, 216 windows, 100,382 window samples and 72 tables passed. |
| [SKV stacks](public/next-gate) and [metadata](public/next-metadata) | 1,792 query rows on 52 stack files, 80 rows on additional integer widths and 22,855,602 scalar and mask positions on 65 metadata files passed. All 145 metadata budget challenges were refused. |
| [Loopback HTTP](public/probes) | All 25 answer and byte-union pairs matched. All 48 shard operations passed. Band-planar reads used eight cold GETs and zero repeat GETs, capped and uncapped. |

The HTTP profiles retained the parent’s request counts. Carve and table still
differed in GET count on ten pairs. Explicit-gap profiles had no duplicate bytes.
Nine other profiles still read overlapping payloads. [Full gate results](gates.json)

{admin(state["admin"],jobs[-1]["cpu"])}

## Scope

This decision covers the frozen SHA, its correctness gates and the three
one-CPU admin comparisons. The [302 external wins and all losses](../README.md)
belong to `23155a0`. This spot check does not repeat those rival studies.
The [run index](RUNS.md) records the platform retries separately from the
independent measurements.
"""


def plot(timing):
    """Within-worker time increases in percent. All coordinates use the unrounded ratios."""
    results=timing["results"]
    out=['<svg xmlns="http://www.w3.org/2000/svg" width="960" height="270" '
         'viewBox="0 0 960 270" role="img" aria-labelledby="title description">',
         '<title id="title">Admin time change compared with 23155a0</title>',
         '<desc id="description">Three paired medians with simultaneous sign limits. '
         'Positive values mean the candidate took longer. All intervals lie between zero '
         'and the five percent slowdown margin.</desc>',
         '<rect width="960" height="270" rx="8" fill="#f7fafb"/>',
         '<g font-family="DejaVu Sans, sans-serif" fill="#172f47">',
         '<text x="24" y="34" font-size="21" font-weight="bold">Admin on one CPU</text>',
         '<text x="936" y="34" text-anchor="end" font-size="15">Paired time increase with simultaneous limits</text>',
         '<path d="M24 50H936" stroke="#c6d3db"/>']

    def x(pct):
        return 234+89*pct

    for i in range(6):
        label=f"{i}%" if i<5 else "5% margin"
        color="#984127" if i==5 else "#3d586b"
        stroke="#ad5133" if i==5 else "#849bac" if i==0 else "#d7e1e6"
        out.append(f'<path d="M{x(i)} 68V224" stroke="{stroke}" stroke-width="1.5"/>')
        out.append(f'<text x="{x(i)}" y="249" fill="{color}" text-anchor="middle" font-size="14">{label}</text>')
    for i,method in enumerate(PATHS):
        row=results[method]
        lo,mid,hi=(row[k] for k in ("change_lower","change_percent","change_upper"))
        must(0<lo<=mid<=hi<5,"Choose a larger plot extent")
        a,b,c=x(lo),x(mid),x(hi)
        y=94+52*i
        name="Plan build + 4 calls" if method=="plan" else NAMES[method]
        out.extend([f'<text x="24" y="{y+5}" font-size="16" font-weight="bold">{name}</text>',
            f'<path d="M{a:.4f} {y}H{c:.4f}" stroke="#00756f" stroke-width="5" stroke-linecap="round"/>',
            f'<circle cx="{b:.4f}" cy="{y}" r="8" stroke="#f7fafb" stroke-width="2" fill="#143d56"/>',
            f'<text x="720" y="{y+5}" font-size="16" font-weight="bold">+{mid:.2f}%</text>',
            f'<text x="936" y="{y+5}" font-size="15" text-anchor="end" fill="#3d586b">{lo:.2f}% – {hi:.2f}%</text>'])
    return "\n".join(out+['</g>','</svg>'])+"\n"
