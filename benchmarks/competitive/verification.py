"""Replay both passes through numerical and transport controls, separately from speed."""
from __future__ import annotations

from collections import Counter
import json

import affine_review
import challenge_review
from evidence import must, read_json
import probe_review
from reproduce import CANDIDATE, ROOT


def summarize(affine):
    runs=affine["checks"]
    rows=affine["disagreements"]
    active=[r for r in runs if r["status"]!="failed"]
    must(sum(sum(r["mismatches"].values()) for r in active)==len(rows),"Lost detail on affine checks")
    return dict(observed=len(active),failed=len(runs)-len(active),valid=sum(r["status"]=="ok" for r in runs),
                changed=sum(bool(r.get("repeat_change")) for r in runs),
                orientation=sum(sum(r["representation_changes"].values()) for r in active),
                rows=sum(r["rows"] for r in active),wrong=sum(r["wrong_rows"] for r in active),
                worst=max((r["max_scaled"] for r in active),default=None),
                distinct_inputs=len({(r["palette"],r["footprint"]) for r in rows}),
                distinct_grids=len({(r["palette"],r["footprint"],r["grid"]) for r in rows}),
                fields=dict(Counter(r["field"] for r in rows)),decisions=dict(Counter(r["decision"] for r in rows)))


def reopen(p):
    # The second record encodes only sections that changed, including nonempty to empty.
    must(set(p["changed"])<=set(p["first"]) and (not p["identical_raw"] or not p["changed"]),
         "Unexplained changes between passes")
    return p["first"],{**p["first"],**p["changed"]}


def load(data):
    revised=data.get("recheck")
    sha=data["candidate"]
    must(bool(revised)==(sha!=CANDIDATE),"Mixed build in verification report")
    base=ROOT/"data"/("recheck" if revised else "rc")/"public"
    def read(key,module):
        value=data["diagnostics"][key] if revised else module.analyze(base/key,sha)
        must(value["candidate"]==sha,"Wrong candidate for "+key)
        return value
    p=read("probes",probe_review)
    extra=read("challenge",challenge_review)
    affine=read("affine",affine_review)
    return dict(candidate=sha,base=base.relative_to(ROOT).as_posix(),
                runs={k:read_json(base/k/"receipt.json")["run"] for k in ("probes","challenge","affine")},
                identical_raw=p["identical_raw"],changed=sorted(p["changed"]),passes=reopen(p),
                challenge=extra,affine=summarize(affine))


def pairs(records):
    """Match the named explicit settings. Bare URLs and baseline policies differ by design."""
    observations={(r["case"],r["policy"],r["api"]):r for r in records}
    for case in probe_review.remote.NAMES:
        for policy in ("source","table","tuned","gap32","gap256"):
            a,b=(observations[case,policy,k] for k in ("carve","zonal_stats"))
            yield dict(case=case,policy=policy,carve=a,table=b,same_bytes=a["united"]==b["united"],
                       same_answer=a["answer"]==b["answer"],same_ranges=a["ranges"]==b["ranges"])


def findings(d):
    """Individual counts, with no mark for an absent result or threshold based on speed."""
    p=d["passes"]
    def add(label,func):
        return [label,*(func(r) for r in p)]
    yield add("Failed checks in the standalone CLI reproducer",lambda r:len(r["cli"]))
    yield add("Sweep transitions that lose the higher maximum",
              lambda r:sum(i["lost_support"] for i in r["edges"]))
    yield add("Sweep maxima different from strict positive area",
              lambda r:sum(len(i["wrong_max"]) for i in r["edges"]))
    for col,name in (("sum","sum"),("count","coverage")):
        yield add("Sweep transitions with decreasing "+name,
                  lambda r:sum(i["decreasing_"+col] for i in r["edges"]))
    for case,field in (("extreme","max"),("masked","mean"),("rank","median")):
        def reversals(r):
            return sum(c["decreases"][field] for c in r["contact"]
                       if c["case"]==case and c["path"].endswith("-6"))
        yield add("Losses of "+field+" support in the six-field bundle",reversals)
    for fmt in ("tif","skv"):
        for key,label in (("observed_ranks","rank vectors"),("observed_majority","majorities")):
            yield add(f"{fmt.upper()} carve · incorrect {label} in 49 diamonds",
                      lambda r:r["ranks"]["carve"][fmt]["diamond"][key])
        for pos,label in ((4,"medians"),(5,"majorities"),(6,"minorities")):
            yield add(f"{fmt.upper()} table · incorrect {label} in 49 diamonds",
                      lambda r:r["ranks"]["table"][fmt+"_combined"]["diamond"][pos])
    yield add("Explicit HTTP pairs with different GET counts, out of 25",
              lambda r:sum(q["carve"]["gets"]!=q["table"]["gets"] for q in pairs(r["transfers"])))
    yield add("Explicit HTTP pairs with different byte unions, out of 25",
              lambda r:sum(not q["same_bytes"] for q in pairs(r["transfers"])))
    yield add("HTTP gap profiles reading a byte more than once, out of 20",
              lambda r:sum(i["duplicate"]>0 for i in r["transfers"] if i["policy"].startswith("gap")))
    yield add("Sharded operation answers verified",lambda r:r["shards"]["verified_operations"])


def output(report,prior=None):
    """Generate an independent report with a matched reference for a replacement."""
    from reporting import page,table
    sha=report["candidate"]
    base=report["base"]
    revised=prior is not None
    if revised:
        must(prior["candidate"]==CANDIDATE!=sha,"Incorrect comparison build")
    result=[]
    put=result.append
    put("# Numerical and transport checks · "+chr(96)+sha[:7]+chr(96))
    def url(key):
        return "https://github.com/FlorentCf/skarve/actions/runs/"+str(report["runs"][key])
    data="data/recheck/export" if revised else "data/export"
    put(f"[Tested commit](https://github.com/FlorentCf/skarve/commit/{sha}) · "
        f"[Diagnostics]({url('probes')}) · [TIFF and vector controls]({url('challenge')}) · "
        f"[Affine controls]({url('affine')}) · [Full accounting](../{data}/verification.json)")
    put("Counts refer to designed inputs. They do not measure exposure in user data. "
        "Differences from strictly positive overlap and reversals during expansion answer separate questions. "
        "A monotone edge tolerance could remove reversals while still missing positive intersections. "
        "A change to the number or placement of requests need not be an error.")
    headers=["Observation","Pass 1","Pass 2"]
    values=list(findings(report))
    if revised:
        put("[Initial results](VALIDATION.md) use the same test definitions. The first two numeric columns "
            "below retain both passes of that build. The detailed sections below this table cover the new build.")
        earlier=list(findings(prior))
        must([a[0] for a in values]==[r[0] for r in earlier],"Different test coverage")
        headers=["Observation","Initial 1","Initial 2",sha[:7]+" · 1",sha[:7]+" · 2"]
        values=[a+r[1:] for a,r in zip(earlier,values,strict=True)]
    put(table(headers,values))
    changes=", ".join(report["changed"]) or "none"
    put(f"The two diagnostic records were {'identical' if report['identical_raw'] else 'different'}. "
        f"Sections with changed counts or traces included in the replay summary · {changes}. "
        "The detailed tables use the first pass unless a change requires both. "
        f"[Raw inputs and answers](../{base}/probes/probes.json) · [Reader](../probe_review.py).")
    for number,r in enumerate(report["passes"],1):
        if number>1 and not report["changed"]:
            continue
        put("## Diagnostic pass "+str(number))
        put("### Widening rectangles")
        put("A one-metre grid, two origins, two directions and steps 0–40 of 2⁻³¹ metres. "
            "The maximum is 7 at contact and 8,192 after any positive expansion under the mathematical rule. "
            "A reversal requires a decrease from one step to the next. "
            "[Sweep driver](../edge_sweep.py) · [CLI checks](../check_candidate.py).")
        put(table(["Origin","Path","Axis","Wrong maxima","Lost maximum","Sum falls","Count falls"],
                  [[a["origin"],a["path"],a["direction"],len(a["wrong_max"]),a["lost_support"],
                    a["decreasing_sum"],a["decreasing_count"]] for a in r["edges"]]))
        put("The [half-height controls](../contact_probe.py) measure the first step with maximum 8,192, "
            "a defined mean or a lower median of 8,192. The exact first step is 1. "
            "A dash means no detected contact. Count incorrect outputs over all sampled steps. "
            "Both metre cases end at 40 and both 10 m UTM cases end at 300. "
            "This table uses the six-field request. All field combinations are in the full accounting.")
        fields={"extreme":"max","masked":"mean","rank":"median"}
        put(table(["Grid","Path","Test","Steps incl. zero","First","Reversals","Wrong field"],
                  [[c["grid"],c["path"],fields[c["case"]],c["rows"],
                    c["first_contact"] if c["first_contact"] is not None else "—",
                    c["decreases"][fields[c["case"]]],c["wrong"][fields[c["case"]]]]
                   for c in r["contact"] if c["path"].endswith("-6")]))
        put("### Discrete decisions")
        put("Wrong answers per 49 geometries in the bundled table request. "
            "Each type also ran in SKV with and without a constant weight. "
            "Short and tall change the upper point by 1/4096 of a pixel. "
            "Changing a ring’s starting vertex or direction preserves its areas. "
            "[Rank inputs](../rank_symmetry.py) · [Separate and combined requests](../rank_table.py).")
        put(table(["Table","Shape",*probe_review.rank_table.RANKS,*probe_review.rank_table.CLASSES],
                  [[label,shape,*errors] for label,groups in r["ranks"]["table"].items()
                   if label.endswith("_combined") for shape,errors in groups.items()]))
        put("### HTTP transactions")
        put("Paired values list carve first and zonal_stats second at identical explicit settings. "
            "The same union means the two readers requested the same set of distinct byte positions. "
            "The same ranges also requires the same intervals and conditional GET flags, ignoring order. "
            "Extra bytes count every transmission beyond the first. At least twice counts distinct positions. "
            "Read-ahead can overlap metadata even when groups do not overlap. "
            "[Settings](../open_policy.py) · [Full trace](../"+base+"/probes/probes.json).")
        def row(q):
            a,c=q["carve"],q["table"]
            def both(field):
                return f"{a[field]:,} / {c[field]:,}"
            return [q["case"],q["policy"],both("gets"),both("body"),both("duplicate"),both("twice"),
                    both("thrice"),"Yes" if q["same_bytes"] else "No","Yes" if q["same_ranges"] else "No"]
        put(table(["Case","Profile","GETs","Body B","Extra B","At least twice B","At least thrice B",
                   "Same union","Same ranges"],[row(q) for q in pairs(r["transfers"])]))
        put("### Sharded Zarr")
        put("Request counts include HEAD and GET. Each pair is the first call and the repeat on the same "
            "open source. The capped trial permits at most 14 requests. "
            "[Access](../shard_access.py) · [Additional operations](../shard_operations.py).")
        put(table(["Reader","Cap","Answers","Requests","GETs","Body B"],
                  [[s["reader"],s["limit"] or "—",s["completed"],
                    *(" / ".join(f"{n:,}" for n in s[k]) for k in ("requests","gets","body"))]
                   for s in r["shards"]["trials"]]))
    put("## Additional regression controls")
    put("Each codec pass plans 32 TIFFs and 320 windows, including partial strips and masked samples. "
        "The mixed GeoPackage contains 416 records. Each of three vector trials also tries a separate "
        "invalid file. The two near-threshold controls have 102 cases each, on two formats and two CPU "
        "budgets. Missing results are shown as dashes. Check exceptions before interpreting a zero. "
        f"[Raw ledger](../{base}/challenge/probes.json) · [Verification](../challenge_review.py).")
    rows=[]
    for i,c in enumerate(report["challenge"]["passes"],1):
        z,v,n=c["codec"],c["vector"],c["rank"]
        rows.append([i,len(c["exceptions"]),z["images"],z["windows"],z["window_differences"],
                     z["table_differences"],v.get("ordered","—"),v.get("differences","—"),
                     v.get("invalid_rejections","—"),
                     *(n.get(k,{}).get("wrong_fields","—") for k in ("geometry","weights"))])
    put(table(["Pass","Exceptions","Images","Windows","Window differences","Table differences",
               "In order","Vector differences","Invalid rejected","Geometry errors","Weight errors"],rows))
    a=report["affine"]
    put("### Affine geometry and masks")
    put(f"Of 168 planned tables, {a['observed']} returned rows, {a['valid']} passed and {a['failed']} failed "
        f"to return a table. Among {a['rows']:,} returned rows, {a['wrong']:,} had a mismatch. "
        f"That covers {a['distinct_inputs']} distinct combinations of footprint and value pattern, "
        f"or {a['distinct_grids']} when distinguishing grids. Differences between equivalent ring "
        f"representations affected {a['orientation']} discrete fields. Repeated table changes · {a['changed']}. "
        f"[All settings](../{data}/affine_checks.csv) · [Rational reference](../affine_oracle.py).")
    if a["fields"]:
        put(table(["Field","Disagreements"],sorted(a["fields"].items())))
        put(table(["Decision","Disagreements"],sorted(a["decisions"].items())))
        put(f"[Every disagreement with exact class masses](../{data}/affine_disagreements.csv). "
            "Counts include both median fields and repeated configurations.")
    return page(result)


def save(report,out):
    body=json.dumps(report,indent=2,sort_keys=True,allow_nan=False)+"\n"
    (out/"verification.json").write_text(body,encoding="utf-8")
