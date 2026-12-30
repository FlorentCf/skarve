"""Assemble the offline Skarve dashboard from the archived, selected results."""
from __future__ import annotations

import argparse
from collections import Counter
import csv
from fractions import Fraction
import json
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
HTML = HERE / "skarve.html"
SOURCE = "9e827bed69287ce60ce560f5f36480d768c9e776"
FOLDERS = ("data/export", "data/recheck/export", "v06/export", "round2/export")
IDS = ("63efb72", "3071aa4", "d4207ab", "23155a0", "c49fa75")
CATEGORIES = ("scope", "panel", "case", "target", "rival", "kind", "clock", "selection",
              "stage", "verdict", "pointwise_direction", "reason")
MEASURES = ("cpus", "horizon", "n", "target_ms", "rival_ms", "ratio", "low", "high",
            "run", "lower_time_pairs")
KEY = ("scope", "panel", "case", "selection", "cpus", "target", "rival", "kind",
       "clock", "horizon", "run", "ratio", "verdict", "target_ms", "rival_ms")


def check(ok, message):
    if not ok:
        raise ValueError(message)


def read(path):
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


def table(folder, name):
    with (ROOT / folder / (name + ".csv")).open(encoding="utf-8", newline="") as src:
        yield from csv.DictReader(src)


def key(row):
    return tuple(row.get(field) or "" for field in KEY)


def legacy(folder):
    """Match the selected stage to its own two medians, including confirmations."""
    def setting(row, engine):
        return (*(row[f] for f in ("series", "stage", "boundary", "case", "cpus")), engine)

    times = {}
    for row in table(folder, "cells"):
        if row["stage"] in ("primary", "confirmation") and row["boundary"] == "warm-files":
            cell = setting(row, row["engine"])
            check(cell not in times, f"Ambiguous measurement {cell}")
            times[cell] = row["ms"]
    for row in table(folder, "decisions"):
        row.update(scope="registered", panel="registered", clock="query", horizon="1",
                   kind="internal" if row["rival"] == "skarve" else "external", selection="all")
        if row["verdict"] != "excluded":
            for side in ("target", "rival"):
                row[side + "_ms"] = times[setting(row, row[side])]
        yield row


def results(folder):
    if folder.startswith("data/"):
        yield from legacy(folder)
        return
    losses = Counter(key(row) for row in table(folder, "losses"))
    specialists = Counter(key(row) for row in table(folder, "specialist"))
    names = ["registered-decisions", "comparisons"]
    if folder == "round2/export":
        names.extend(["conversion", "admin-pairs"])
    for name in names:
        for row in table(folder, name):
            slower = bool(row["ratio"]) and float(row["ratio"]) < 20 / 21
            check(slower == (row["loss_over_5"] == "True"), f"Loss threshold drift {key(row)}")
            if slower:
                losses[key(row)] -= 1
            if row["scope"] == "specialist":
                specialists[key(row)] -= 1
            yield row
    check(not any(losses.values()), f"Unmatched loss in {folder}")
    check(not any(specialists.values()), f"Unmatched specialist in {folder}")


def number(value):
    if not value:
        return None
    return int(value) if value.isdigit() else float(value)


def pack(row, codes):
    formal = row["scope"] in ("registered", "specialist")
    if row["verdict"] != "excluded":
        bounds = row["simultaneous" if formal else "pointwise"]
        lo, hi = json.loads(bounds)
        check(0 < lo <= float(row["ratio"]) <= hi, f"Invalid bounds {key(row)}")
        check(row["target_ms"] and row["rival_ms"], f"Missing time {key(row)}")
        row.update(low=str(lo), high=str(hi))
    else:
        check(not row["ratio"], "Excluded ratio")
    return [codes.setdefault(row.get(k, ""), len(codes)) for k in CATEGORIES] + [
        number(row.get(k)) for k in MEASURES]


def final_check():
    data = read("round2/final/summary.json")
    admin = data["admin"]
    check(data["verdict"] == "GO" and not data["issues"] and data["release"]["ready"],
          "Unexpected release status")
    check(data["ci_passed"] == sum(job["required"] for job in data["release"]["checks"]),
          "CI job count changed")
    pairs = list(table("round2/final", "pairs"))
    for name, result in admin["results"].items():
        subset = [p for p in pairs if p["method"] == name and p["warmup"] == "False"]
        check(len(subset) == 61 and all(p["identical"] == "True" for p in subset),
              "Missing paired answers")
        ratios = sorted(Fraction(r["previous_ms"]) / Fraction(r["candidate_ms"]) for r in subset)
        for field, rank in zip(("lower", "ratio", "upper"), (21, 31, 41)):
            check(float(ratios[rank - 1]) == result[field], "Final ratio drift")
        for field in ("previous_ms", "candidate_ms"):
            check(median(float(r[field]) for r in subset) == result[field], "Final timing drift")
        check(result["excludes_over_5"] and result["verdict"] == "equivalent", "Parity drift")
    return dict(sha=data["candidate"], parent=data["parent"], status=data["verdict"],
                jobs=data["ci_passed"], steps=data["steps"]["checked"],
                fixed=data["steps"]["delta"]["repaired"], ids=data["identity"]["unique"],
                budgets=sum(data["identity"]["budget"].values()), blocks=data["blocks"]["rows"],
                extra=data["extra"]["geometry"]["checked"], controls=data["controls"],
                pairs=len(pairs) // len(admin["results"]) - 1, fields=admin["fields"],
                admin=admin["results"], run=admin["source"])


def release_check(final, *, subset=False, retest=False, cursor=False):
    retest = retest or cursor
    subset = subset or retest
    folder = "round2/final/v060" + ("/subset" if subset else "")
    target = ("516d5cc6d4847370806bf7aececb871689ce5e3e" if subset else
              "6f9049602db87bdf02b486204a801ac706319d21")
    if retest:
        folder += "/retest"
        target = "8a91b079d5c5652b2430c2292e8ede65ce8dfb0c"
    if cursor:
        folder += "/cursor"
        target = "755a6a7d59b70385e6618553d69f1fdd4265665d"
    data = read(folder+"/summary.json")
    runs = {r["study"]:r["source"] for r in read(folder+"/runs.json")}
    admin = data["admin"]
    check(data["candidate"]==target and
          data["baseline"]==final["sha"] and data["verdict"] in ("GO","HOLD") and
          runs["final-admin"]==admin["source"], "Unexpected release check")
    layout = []
    selections = {}
    for name in ("layouts","direct"):
        for record in table(folder,name):
            row = {k:float(record[k]) for k in (
                "default_ms","reference_ms","ratio","lower","upper","change_pct")}
            row.update({k:record[k] for k in ("panel","case","shape","result")})
            row.update(run=runs["layout-"+row["panel"]], cpus=int(record["cpus"]),
                       target=record.get("target","direct"),reference=record.get("reference","rc-direct"))
            identity = (row["case"],row["shape"],row["cpus"])
            if "selected" in record:
                bands = json.loads(record["selected"])
                check(selections.setdefault(identity,bands)==bands and len(bands)==len(set(bands)) and
                      all(type(b) is int and b>0 for b in bands), "Mismatched band selection")
            row["bands"] = selections[identity]
            for k in ("default_build_ms","reference_build_ms","bytes","reference_bytes"):
                if record.get(k):
                    row[k] = float(record[k])
            check(row["lower"]<=row["ratio"]<=row["upper"] and
                  (row["ratio"]<20/21)==(record["slower_5"]=="True"),"Invalid layout result")
            layout.append(row)
    check(len(layout)==432 and len({(r["case"],r["cpus"],r["shape"],r["reference"])
          for r in layout})==432, "Missing layout comparison")
    lookup = {(r["case"],r["shape"],r["cpus"],r["reference"]):r for r in layout}
    for repeat in table(folder,"signals"):
        item = lookup[repeat["case"],repeat["shape"],int(repeat["cpus"]),repeat["reference"]]
        check((subset or item["ratio"]<20/21) and "repeat" not in item and
              item["change_pct"]==float(repeat["initial_change"]), "Mismatched fresh-process pair")
        item.update(repeat=float(repeat["change_pct"]), repeat_result=repeat["result"],
                    repeat_run=int(repeat["run"]),repeat_low=float(repeat["lower"]),
                    repeat_ms=float(repeat["current_ms"]),repeat_reference_ms=float(repeat["reference_ms"]),
                    launches_over_5=int(repeat["launches_over_5"]),
                    repeat_high=float(repeat["upper"]))
    check(all("repeat" in r if r["ratio"]<20/21 else subset or "repeat" not in r for r in layout)
          and sum("repeat" in r for r in layout)==data["fresh"]["signals"],
          "Incomplete public follow-up")
    if subset:
        check(all("repeat" in r for r in layout if r["reference"]=="rc-skv"),"Missing auto follow-up")
        if retest:
            check(all("repeat" in r for r in layout if r["reference"].startswith("rc-")),
                  "Missing version comparison")
        panels = {
            "direct-repeats": ({"a":"fresh-direct-a","b":"fresh-direct-b"},"rc-direct",24),
            "grid-repeats": ({"a":"fresh-grid-a","b":"fresh-grid-b"},"rc-skv",24)
        }
        if not retest:
            panels.pop("grid-repeats")
            panels["portability"] = ({"c":"unseen-check-a","d":"unseen-check-b"},None,36)
        for name,(ids,ref,n) in panels.items():
            settings = set()
            for more in table(folder,name):
                identity = (more["case"],more["shape"],int(more["cpus"]),more["reference"])
                settings.add(identity)
                item = lookup[identity]
                check(item["panel"]=="unseen" and
                      (item["reference"]==ref if ref else "repeat" in item),
                      "Unexpected supplemental repeat")
                worker, = (k for k,tag in ids.items() if runs[tag]==int(more["run"]))
                for field in ("run","change_pct","current_ms","reference_ms","lower","upper","result"):
                    key = "extra_"+worker+"_"+field
                    check(key not in item,"Duplicate supplemental repeat")
                    item[key] = (more[field] if field=="result" else int(more[field]) if field=="run"
                                 else float(more[field]))
            items = [lookup[k] for k in settings]
            check(len(items)==n and all("extra_"+k+"_result" in r for k in ids for r in items),
                  "Missing extra workers")
            if ref:
                screen = "direct_screen" if ref=="rc-direct" else "grid_screen"
                check(sum(r["extra_a_result"]==r["extra_b_result"]=="loss" for r in items)==
                      data[screen]["both"],"Unexpected worker outcome")
            else:
                check(sum(r["extra_c_result"]==r["extra_d_result"]==r["repeat_result"]=="loss"
                          for r in items)==data["portability"]["repeated_on_both"],"Missing secondary repeats")
        if retest:
            check(sum(r["reference"].startswith("rc-") and
                      (r["repeat_result"]=="loss" or r.get("extra_a_result")==r.get("extra_b_result")=="loss")
                      for r in layout)==data["losses"]["regressions"],"Miscounted regressions")
            for r in layout:
                r["first_blocks"] = r["result"]=="loss" and (
                    r["reference"]==r["target"] or r["target"]=="band256" and r["reference"]=="rc-skv")
            for fixed in table(folder,"edge256"):
                item = lookup[fixed["case"],fixed["shape"],int(fixed["cpus"]),"rc-skv"]
                check(item["run"]==int(fixed["run"]) and item["target"]==fixed["chosen"] and
                      "fixed_ms" not in item and item["reference_ms"]==float(fixed["reference_ms"]),
                      "Unmatched fixed-edge record")
                item["fixed_recipe"] = fixed["previous"]
                item["fixed_result"] = fixed["result"]
                for name in ("change_pct","lower","upper","ratio"):
                    item["fixed_"+name] = float(fixed[name])
                item["fixed_ms"] = float(fixed["fixed_ms"])
                check((item["fixed_upper"]<20/21)==(item["fixed_result"]=="loss"),"Wrong 256 decision")
            check(sum("fixed_ms" in r for r in layout)==72,"Missing 256 comparison")
            diag = read(folder+"/stability-runs.json")
            match = {r["source"]:r["variant"] for r in diag}
            if cursor:
                check(data["stability"]["cli_mismatches"]==len(diag)==2 and
                      all(record["cli"]!=record["initial_cli"] and not record["same_cli"] and
                          record["library"]==data["library"] and record["same_libraries"] for record in diag),
                      "Supplementary CLI difference must be visible")
            check(len(match)==len(diag)==data["stability"]["runs"],"Missing diagnostic")
            check(bool(diag)==(ROOT/folder/"stability.csv").is_file(),"Unmatched first-pass study")
            for t in table(folder,"stability") if diag else ():
                item = lookup[t["case"],t["shape"],int(t["cpus"]),t["reference"]]
                check(item["first_blocks"]==(t["original_gate"]=="True"),"Gate mismatch")
                if t["worker"]=="first":
                    check(item["run"]==int(t["run"]) and item["change_pct"]==float(t["change_pct"]),
                          "Changed first pass")
                    continue
                worker = match[int(t["run"])]
                check(worker==t["worker"] and "control_"+worker+"_run" not in item,"Wrong worker")
                for name in ("run","change_pct","current_ms","reference_ms","lower","upper","result"):
                    item["control_"+worker+"_"+name] = (t[name] if name=="result" else
                        int(t[name]) if name=="run" else float(t[name]))
            for worker in ("a","b"):
                check(all(("control_"+worker+"_run" in r)==(r["panel"] in data["stability"]["panels"])
                          for r in layout),"Missing comparison on diagnostic worker")
            check(sum(r["first_blocks"] for r in layout)==data["stability"]["original"]==
                  data["losses"]["first_blocking"],"Wrong first-pass count")
        gate = data["primary"]
        check(len(gate["rows"])==6 and sum(r["primary"] for r in gate["rows"])==4 and
              gate["cleared"]==sum(r["primary"] and r["cleared"] for r in gate["rows"]),
              "Incomplete release gate")
        targets = data.get("targets",{}).get("rows",[])
        files = ["launches","extra-launches"]
        if retest:
            check(len(targets)==8 and sum(r["cleared"] for r in targets)==data["targets"]["cleared"]
                  and len({(r["case"],r["shape"],r["cpus"],r["reference"]) for r in targets})==8,
                  "Incomplete retest")
            files += ["direct-launches","grid-launches"]
        launches = {}
        for file in files:
            for v in table(folder,file):
                k = v["case"],v["shape"],int(v["cpus"]),v["reference"],int(v["run"])
                launches.setdefault(k,[]).append(v)
        for r in gate["rows"]+targets:
            identity = r["case"],r["shape"],r["cpus"],r["reference"]
            row = lookup[identity]
            store = r["case"]=="brussels_20_stores"
            extra = "stores" if store else "direct" if r["method"]=="direct" else "grid"
            main = "fresh-belgium" if store else "fresh-unseen"
            check(store==("primary" in r) and r["workers"][0]["run"]==row["repeat_run"] and
                  r["workers"][0]["change_pct"]==row["repeat"] and
                  [w["run"] for w in r["workers"]]==
                  [runs[t] for t in (main,"fresh-"+extra+"-a","fresh-"+extra+"-b")] and
                  r["cleared"]==(r["lower"]>20/21 and all(w["ratio"]>20/21 for w in r["workers"])),
                  "Wrong target estimate")
            r["samples"] = []
            for worker in r["workers"]:
                points = [dict(run=worker["run"],launch=int(v["launch"]),first=v["first"],
                               current_ms=float(v["current_ms"]),reference_ms=float(v["reference_ms"]),
                               ratio=float(v["ratio"]),
                               current_cpu_ms=float(v["current_cpu_ms"]),reference_cpu_ms=float(v["reference_cpu_ms"]),
                               current_logical_read=int(v["current_logical_read"]),
                               reference_logical_read=int(v["reference_logical_read"]))
                          for v in launches[(*identity,worker["run"])]]
                check([v["launch"] for v in points]==list(range(21)) and
                      median(v["ratio"] for v in points)==worker["ratio"] and
                      sum(v["ratio"]<20/21 for v in points)==worker["over"],"Changed worker detail")
                r["samples"].extend(points)
            pooled = sorted(v["ratio"] for v in r["samples"])
            ranks = (21,31,41) if store else (20,31,42)
            check([pooled[i] for i in ranks]==[r["lower"],r["ratio"],r["upper"]],
                  "Combined launch distribution changed")
    return dict(sha=data["candidate"],parent=data["baseline"],status=data["verdict"],folder=folder,
                targets=data.get("targets"),stability=data.get("stability"),review=data.get("source_review"),spans=data.get("spans"),
                fixedRemote=data.get("fixed_remote"),grid=data.get("grid_screen"),lossesSummary=data.get("losses"),
                gate=data.get("primary"),screen=data.get("direct_screen"),local=data.get("local"),bindings=data.get("bindings"),
                issues=data["issues"],jobs=sum(data["release"]["passed"]),steps=data["steps"]["checked"],
                fixed=data["steps"]["delta"]["repaired"],ids=data["identity"]["unique"],
                budgets=sum(data["identity"]["budget"].values()), blocks=data["blocks"],
                extra=data["extra"]["geometry"]["checked"],controls=data["controls"],pairs=61,
                fields=admin["fields"],admin=admin["results"],run=admin["source"],layout=layout,
                remote=data["remote"],first=data.get("initial_remote"),surface=data["surface"],
                overlap=data["http_overlap"],audit=data["audit"],studies=data["study_count"])


def reader_history(*studies):
    """Match the four raw series for each first-pass hold to the published medians."""
    selected = {(v["sha"], r["case"], r["shape"], r["cpus"], r["reference"]):r
                for v in studies for r in v["layout"] if r.get("first_blocks")}
    for row in table(studies[-1]["folder"],"reader-pairs"):
        key = (row["candidate"],row["case"],row["shape"],int(row["cpus"]),row["reference"])
        entry = selected[key]
        worker = row["worker"]
        check(worker in ("first","a","b","fresh") and row["panel"]==entry["panel"],"Unknown check")
        series = entry.setdefault("readers",{}).setdefault(worker,[])
        check(int(row["sample"])==len(series)+1 and int(row["pairs"])==(9 if worker=="fresh" else 1),
              "Incorrect trial count")
        prefix = {"first":"","a":"control_a_","b":"control_b_","fresh":"repeat_"}[worker]
        values = {k:float(row[k]) for k in ("ratio","change_pct","current_ms","reference_ms",
                  "current_cpu_ms","reference_cpu_ms","current_logical_read","reference_logical_read",
                  "current_physical_read","reference_physical_read")}
        check(int(row["run"])==int(entry[prefix+"run"]) and
              abs(100*(1/values["ratio"]-1)-values["change_pct"])<1e-8 and
              (values["ratio"]<20/21)==(row["over_5"]=="True"),"Mismatched reader pair")
        series.append(dict(**values,sample=int(row["sample"]),pairs=int(row["pairs"]),
                           run=int(row["run"]),first=row["first"]))
    for r in selected.values():
        for worker,prefix in (("first",""),("a","control_a_"),("b","control_b_"),("fresh","repeat_")):
            samples = r["readers"][worker]
            current = {"first":"default_ms","fresh":"repeat_ms"}.get(worker,prefix+"current_ms")
            change = "repeat" if worker=="fresh" else prefix+"change_pct"
            check(len(samples)==(21 if worker=="fresh" else 61) and
                  median(p["current_ms"] for p in samples)==r[current] and
                  median(p["reference_ms"] for p in samples)==r[prefix+"reference_ms"] and
                  abs(median(p["change_pct"] for p in samples)-r[change])<1e-8,
                  "Incorrect reader medians")


def model():
    final = final_check()
    codes = {"": 0}
    versions = []
    builds = [read("data/rc/runs.json")["candidate"], read("data/recheck/freeze.json")["branch_commit"],
              *(read(path + "/summary.json")["engine"] for path in FOLDERS[2:])]
    check(tuple(sha[:7] for sha in [*builds, final["sha"]]) == IDS and builds[-1] == final["parent"],
          "Incorrect version chain")
    labels = {r["case"]: r["label"] for r in table(FOLDERS[0], "cells")
              if r["stage"] == "primary" and r["boundary"] == "warm-files"}
    check(len(labels) == 9, "Unexpected workload count")
    for folder, sha in zip(FOLDERS, builds):
        rows = []
        prices = {}
        for row in results(folder):
            if row["scope"] == "registered":
                series = "confirm-" if row["stage"] == "confirmation" else "closed-"
                check(row["series"] == series + sha[:7], "Mismatched study")
            if row["scope"] == "conversion" and row["ratio"]:
                prices[len(rows)] = {k: number(row[k]) for k in (
                    "query_ms", "target_preparation_ms", "model_first", "observed_first",
                    "observed_sustained", "min_build_ms", "max_build_ms")}
            rows.append(pack(row, codes))
        versions.append(dict(sha=sha, folder=folder, rows=rows, prices=prices))
    retest = release_check(final,retest=True)
    release = release_check(final,cursor=True)
    reader_history(retest,release)
    return dict(source=SOURCE, final=final, previous=release_check(final),
                subset=release_check(final,subset=True), retest=retest, release=release,
                versions=versions, labels=labels, codes=list(codes),
                categories=CATEGORIES, measures=MEASURES)


def compact(data):
    return json.dumps(data, ensure_ascii=False, allow_nan=False, separators=(",", ":"))


def render():
    data = model()
    # Keep one comparison per line so any data changes can be reviewed in a diff.
    payload = compact(data).replace("],[", "],\n[").replace("<", "\\u003c")
    html = (HERE / "template.html").read_text(encoding="utf-8")
    scripts = [(HERE / name).read_text(encoding="utf-8").rstrip()
               for name in ("app.js", "results.js", "history.js", "release.js")]
    for tag, body in (("DATA", payload), ("STYLE", (HERE / "style.css").read_text(encoding="utf-8")),
                      ("APP", "\n\n".join([*scripts, "render();"]))):
        marker = "@@" + tag + "@@"
        check(html.count(marker) == 1, f"Missing or duplicate {marker}")
        html = html.replace(marker, body.rstrip())
    return html.encode("utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Compare with the tracked file")
    args = parser.parse_args()
    output = render()
    if args.check:
        check(HTML.read_bytes() == output, "Stale dashboard. Rebuild with build.py")
    else:
        HTML.write_bytes(output)
    print(f"{HTML.name} · {len(output):,} bytes · {'verified' if args.check else 'built'}")
