"""Replay both passes through numerical and transport controls, separately from speed."""
from __future__ import annotations

from collections import Counter
import json

import affine_review
import challenge_review
from evidence import must, read_json
import probe_review
import partition_review
import strip_review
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
                runs={k:read_json(base/k/"receipt.json")["run"]
                      for k in ("probes","challenge","affine","partitions","prefixes")},
                identical_raw=p["identical_raw"],changed=sorted(p["changed"]),passes=reopen(p),
                partitions=partition_summaries(read("partitions",partition_review)),
                prefixes=read("prefixes",strip_review),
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
    result.extend(partition_section(report,prior))
    result.extend(strip_section(report,prior))
    return page(result)


def save(report,out):
    body=json.dumps(report,indent=2,sort_keys=True,allow_nan=False)+"\n"
    (out/"verification.json").write_text(body,encoding="utf-8")

def partition_summaries(report):
    known=report["known"]
    order=list(known)
    layouts=list(partition_review.p.FORMATS)
    summary=[]
    for i,totals in enumerate(report["summary"],1):
        observations=[r for r in report["records"] if r["rep"]==i]
        must(len(observations)==len(order)*len(layouts) and
             {(r["case"],r["layout"]) for r in observations}=={(k,n) for k in order for n in layouts},
             "Incomplete merge ledger")
        must(totals==partition_review.counts(observations),"Changed merge summary")
        cases={k:partition_review.counts([r for r in observations if r["case"]==k]) for k in order}
        by_format={n:partition_review.counts([r for r in observations if r["layout"]==n]) for n in layouts}
        summary.append(dict(all=totals,by_case=cases,by_format=by_format))
    return dict(passes=summary,identical=report["identical"])


def partition_section(report,prior=None):
    from reporting import table
    current=report["partitions"]
    header="https://github.com/FlorentCf/skarve/actions/runs/"+str(report["runs"]["partitions"])
    yield "## Splitting a polygon across four windows"
    yield ("All four windows come from the same raster. The [run]("+header+") reads a stripped "
           "and a tiled LZW TIFF and two SKVs with 64- or 256-pixel chunks. Every case has a whole "
           "request, a ranks-only request and two different splits. All 24 permutations of each set of "
           "four parts use the same [geometry and class values](../partition_probe.py). "
           "[Raw outputs](../"+report["base"]+"/partitions/probes.json) · [Independent replay](../partition_review.py).")
    yield ("The partials are combined once per order. A whole call and a merge can agree on a wrong "
           "answer. Wrong compares against exact areas using strict ranks and classes and the registered "
           "numerical bound for additive fields. Different compares a complete vector of returned fields "
           "with the whole request, including final digits. A changed order means more than one such vector "
           "across the permutations. Missing answers have no score. The two negative controls omit and "
           "duplicate the southeastern window. Each part covers a positive area.")
    items=[(report["candidate"][:7],current)]
    if prior:
        items.insert(0,(prior["candidate"][:7],prior["partitions"]))
    def totals():
        for label,info in items:
            for n,stage in enumerate(info["passes"],1):
                r=stage["all"]
                yield [label,n,r["whole"]["returned"],r["whole"]["wrong"],r["ranks"]["returned"],
                       r["ranks"]["wrong"],r["merged"],r["wrong"],r["compared"],r["differs"],r["order_changes"],
                       r["incomplete"],r["omitted_incomplete"],r["duplicate_rejected"]]
    yield ("Each pass plans 60 whole and 60 rank-only calls, 120 splits and 2,880 full merges. "
           "The last two columns count correct handling of 120 tests each.")
    yield table(["Build","Pass","Whole","Wrong","Rank only","Wrong","Merges","Wrong","Compared",
                 "Different","Changed orders","Missing completion","Omission flagged","Duplicate rejected"],
                totals())
    def subrow(name,r):
        return [name,r["whole"]["wrong"],r["ranks"]["wrong"],r["bundle_changes"],r["merged"],
                r["wrong"],r["differs"],r["order_changes"]]
    for i,stage in enumerate(current["passes"],1):
        if i==2 and current["identical"]:
            continue
        yield "### Partition detail · pass "+str(i)
        if current["identical"]:
            yield "The two passes produced identical records."
        yield ("Each case row combines four formats and 192 planned full merges. Each format row combines "
               "all 15 cases. Bundle changes count differences on common rank fields between the two whole "
               "requests. The full accounting includes returned and compared counts per row.")
        yield table(["Group","Wrong whole","Wrong ranks","Bundle changes","Merges","Wrong merges",
                     "Different from whole","Changed orders"],
                    (subrow(k,g) for key in ("by_case","by_format") for k,g in stage[key].items()))
        s=stage["all"]
        names=sorted(set(s["fields"])|set(s["whole"]["fields"])|set(s["ranks"]["fields"])|set(s["disagree"]))
        if names:
            yield table(["Field","Wrong whole","Wrong ranks only","Wrong merges","Different from whole"],
                        [[k,s["whole"]["fields"].get(k,0),s["ranks"]["fields"].get(k,0),s["fields"].get(k,0),
                          s["disagree"].get(k,0)] for k in names])

def strip_section(report,prior=None):
    from reporting import table
    current=report["prefixes"]
    run=report["runs"]["prefixes"]
    yield "## Small windows in large LZW blocks"
    yield ("The [additional run](https://github.com/FlorentCf/skarve/actions/runs/"+str(run)+") "
           "starts with a shallow request. Each of the [nine images](../strip_windows.py) has a "
           "separate pass through 24 windows on one handle and eight fresh table calls of 129 zones "
           "each. Test shallow then mixed batches. Each uses one thread, then four "
           "threads with three zone orders. Each rectangle is small. Some groups need "
           "the last row of the first block. The test makes no claim about which optimizations ran.")
    yield ("For each window compare typed little-endian samples and mask bytes with "
           "[a coordinate-based calculation](../strip_review.py). For each zone and band compare "
           "the sum, count, minimum and maximum. Dyadic values make these small sums exactly "
           "representable. Empty zones allow null or zero sums with no extrema. Failures before "
           "a result count separately. A difference across orders counts a returned table "
           "whose reordered digest differs from the first available for that batch. "
           "[Raw outputs](../"+report["base"]+"/prefixes/probes.json).")
    items=[(report["candidate"][:7],current)]
    if prior:
        items.insert(0,(prior["candidate"][:7],prior["prefixes"]))
        changed=[k for k,s in current["inputs"].items() if s!=prior["prefixes"]["inputs"][k]]
        yield ("Different input fingerprints for "+", ".join(changed)+"." if changed else
               "All nine compressed input files match the original byte for byte.")
    def row(prefix,q):
        return [*prefix,*[q.get(k,0) for k in ("windows","samples","wrong_windows","failed_handles",
                "failed_windows","tables","failed_tables","rows","bands","wrong_bands","changed_order")]]
    headers=["Windows","Samples","Wrong windows","Failed raw handles","Window errors","Tables","Failed tables",
             "Zone rows","Zone and band pairs","Wrong pairs","Order differences"]
    yield table(["Build","Pass",*headers],(row([key,i],v)
                for key,entry in items for i,v in enumerate(entry["passes"],1)))
    yield ("The repeated pass changed on "+", ".join(current["changed"])+"."
           if current["changed"] else "Both passes returned identical observations on this build.")
    for i in range(len(current["passes"]) if current["changed"] else 1):
        yield "### Small window detail · pass "+str(i+1)
        yield table(["Image",*headers],(row([s.name],current["details"][s.name][i]["counts"])
                    for s in strip_review.sw.IMAGES))
