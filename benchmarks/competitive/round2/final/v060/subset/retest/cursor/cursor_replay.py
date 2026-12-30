"""Replay the source change, controls, original timing protocol and new worker records."""
from revision import BASE,HERE,RETEST,PREV,SHA,PARENT,RUNS
import cursor_pairs
import cursor_receipts as archive
import source_cursor
import replay_retest as core
import tables_retest as tables
from gates import must,read_json
from paired import key,entry
from stability_retest import first_failure


def score(jobs,cells,direct,readers):
    required = [r for r in cells if first_failure(r)]
    if required:
        import stability_retest as check
        from unittest.mock import patch
        with patch.multiple(check,PLAN=archive.CHECKS,PROTOCOL=archive.PROTOCOL,PATH=archive.PATH):
            return check.score(jobs,cells,direct,readers)
    must(not (HERE/"stability").exists(),"Unexpected additional study")
    return dict(panels=[],original=0,runs=0,extra_contrasts=0,again_both=0,again_once=0),[],[]


def report(summary,runs,records,signals):

    item, = (r for r in signals if key(r)==("byte","spread",1,"default","band256"))
    lines = ["# Byte spread on one CPU","",
        "[Decision](README.md) · [Initial comparisons](layouts.csv) · [Fresh pairs](launches.csv) · "
        "[Previous diagnostics](../STABILITY_RESULTS.md)","",
        "This query reads bands 5, 1, 4 and 2 from SKV files made by the same build. The new default and "
        "explicit band256 use 256-pixel chunks without a predictor. The previous long-lived reader pair "
        "showed +11.55%, followed by +0.47% and −0.31% in two supplementary studies. Its 21 fresh starts "
        "gave −0.45%. The new study retained this comparison in advance regardless of its initial timing.","",
        *tables.table(["Processes","Default ms","Explicit ms","Paired change","Decision"],
            [["One pair, 61 rounds",f'{item["initial_ms"]:.6f}',f'{item["initial_reference_ms"]:.6f}',
              tables.pct(item["initial_change"]),item["initial_result"]],
             ["21 pairs, nine rounds each",f'{item["current_ms"]:.6f}',f'{item["reference_ms"]:.6f}',
              tables.pct(item["change_pct"]),item["result"]]]),"",
        f'The new simultaneous interval for the fresh process pairs is {tables.interval(item)}. '
        'The original rules for matching explicit layouts and one-byte version checks are unchanged. '
        '[Protocol](STABILITY.md)']
    if not summary["original"]:
        must(not runs and not records and summary["runs"]==0,"Unexpected diagnostics")
        return tables.finish(lines+["","All first-pass release checks passed. No additional workers were needed."])
    return additional(lines,summary,runs,records,signals)


def additional(lines,summary,runs,records,signals):
    from tables_retest import label,run,table,finish,pct,interval
    flagged = [r for r in records if r["original_gate"]]
    relevant = {key(r) for r in flagged}
    repeats = [r for r in signals if key(r) in relevant]
    must(len(repeats)==summary["original"] and len(flagged)==3*len(repeats),"Missing fresh counterpart")
    lines += ["","## First-pass checks requiring two more workers","",
        f'The original rule failed in {len(repeats)} comparisons. Both other workers repeated the loss in '
        f'{summary["again_both"]} cases. One of the two repeated it in {summary["again_once"]} cases. '
        "The original failures still count. Each study uses 61 pairs, with current results first in each column.",""]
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



def reports(record,jobs,index,costs,builds,signals,sup,fixed):
    checks = read_json(RETEST/"summary.json")
    must(checks["candidate"]==PARENT and checks["baseline"]==BASE and checks["fresh"]["signals"]==178,
         "Wrong parent archive")
    output = tables.reports(record,jobs,index,costs,builds,signals,sup,fixed)
    output["CONTROL_RUNS"] = archive.control_table(jobs)
    def targets(s):
        return {key(r):r for group in ("primary","targets") for r in s[group]["rows"]}
    parent,current = targets(checks),targets(record)
    must(parent.keys()==current.keys() and len(current)==14,"Different targets")
    primary = list(current)[:1]+list(current)[6:]
    output["TARGETS"] += tables.finish(["","## Three-worker changes since the previous review","",
        "Both versions were measured against the approved build on their own workers. These are the "
        "changes relative to that common reference. Absolute times from different runners are separate.","",
        *tables.table(["Query",PARENT[:7],SHA[:7],"New simultaneous limits","Margin"],
             [[tables.label(current[k]),tables.pct(parent[k]["change_pct"]),tables.pct(current[k]["change_pct"]),
               tables.interval(current[k]),"Pass" if current[k]["cleared"] else "Open"] for k in primary])])
    info = record["release"]
    lines = ["# Public evidence for "+SHA[:7],"",
        "[Handoff and job identities](handoff.json) · [Attempts](ci-attempts.json) · "
        "[Distribution steps](build-steps.json) · [Artifact metadata](artifacts.json) · [All digests](runs.json)","",
        f'The independent review checked four CI jobs from {tables.run(RUNS[0])}, 13 distribution jobs from '
        f'{tables.run(RUNS[1])} and {info["distribution"]["records"]} artifact records across seven platforms. '
        'This review checks the build metadata and does not reinstall the packages. '
        f'The publication audit found {record["audit"]["findings"]} issues in {record["audit"]["locations"]:,} locations.',"",
        "The first CI attempt did not finish. The [macOS job]("+tables.ORG+"/actions/runs/52795316899/job/163418815127) "
        "received no runner. The [Linux ExactExtract job]("+tables.ORG+"/actions/runs/52795316899/job/163418815068) "
        "hit its 40-minute timeout installing prerequisites before the tests. The retry kept the same commit. "
        "The counts above use the final successful roster. [All attempts](ci-attempts.json) preserve the cancellations.","",
        f'All {len(jobs)} independent measurements and their read-only artifact reviews used the public '
        'Ubuntu workflow on the evaluation branch. All jobs used the candidate library with SHA-256 '
        f'`{record["library"]}`.',"",
        *tables.table(["Study","Measurement","Review","Processor","Evaluation driver"],
          [[f'[{r["study"]}]({r["folder"]})',tables.run(r["source"]),tables.run(r["review"]),r["cpu"],
            f'[`{r["driver"][:7]}`]({tables.ORG}/commit/{r["driver"]})'] for r in jobs]),"",
        "[Decision](README.md) · [Reproduce](METHODS.md) · [Verify the records](cursor_receipts.py)"]
    output["RUNS"] = tables.finish(lines)
    return output


if __name__=="__main__":
    import sys
    core.main(archive=archive,manual=source_cursor.review,diagnostics=sys.modules[__name__],reports=reports)
