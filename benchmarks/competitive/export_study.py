"""Produce reproducible, offline review files from the verified study."""
from __future__ import annotations

import argparse
import csv
import gzip
import io
import json
from pathlib import Path

from agreement import CASES, MANIFEST, REG, ROOT
from evidence import must
from study import CANDIDATE, gather
from method_index import counted, lookup
from costs import format_choices
from tradeoffs import advantage, external, faster
from stability import diagnostics, host_checks, replication_checks
from strongest import strongest
from payback import payback
from thread_settings import columns as thread_columns

RASTERS = {
    "pop.tif":"WorldPop · Djibouti",
    "pop-v2.zarr":"WorldPop · Zarr v2",
    "pop-v3.zarr":"WorldPop · Zarr v3",
    "pop-shard.zarr":"WorldPop · Sharded Zarr v3",
    "pop-cog.tif":"WorldPop · Djibouti COG",
    "rwanda_pop-cog.tif":"WorldPop · Rwanda COG",
    "night-cog.tif":"Night lights · Rwanda COG",
    "rwanda_pop.tif":"WorldPop · Rwanda",
    "dem.tif":"EU DEM · São Miguel",
    "night.tif":"Night lights · Rwanda",
    "landsat.tif":"Landsat · original",
    "azores.tif":"Land cover · São Miguel",
    "buildings.tif":"Buildings · Rwanda",
    "fragments.tif":"Landsat · 32-pixel blocks",
    "gpw.tif":"GPW · São Miguel",
    "rgb.tif":"Sparse RGB",
    "stress.tif":"Synthetic 20-band stress",
    "temperature.tif":"Air temperature · 20 days",
    "building-grid":"Building indicators · Rwanda",
    "worldpop_bel_100m":"WorldPop · Belgium",
    "worldpop_bel_20band":"WorldPop · Belgium age and sex",
    "cri_ppp_2020_UNadj":"WorldPop · Costa Rica",
    "lka_ppp_2020_UNadj":"WorldPop · Sri Lanka",
    "mwi_ppp_2020_UNadj":"WorldPop · Malawi",
    "worldcover_10m_cog":"ESA WorldCover",
    "copernicus_dem_30m_utm":"Copernicus DEM",
    "copernicus_live":"Copernicus DEM · native S3 tile",
    "many-zones/raster.tif":"Synthetic hills · 100M pixels",
}
BOUNDARIES = {
    "decoded":"Decoded raster and zones in memory",
    "bundle":"Four sources at once",
    "arrivals":"Four successive rasters",
    "warm-files":"Warm process, reopen files",
    "cold":"Cold process, API",
    "cli":"Cold process, native CSV",
    "cli-geojson":"Cold process, native GeoJSON",
    "prepared":"Prepared zones",
    "resident":"Resident raster",
    "persistent":"Persistent session",
    "reuse":"Session total including construction",
    "constrained":"RSS limit",
    "database":"Local database session",
    "default":"Package defaults",
    "http":"Metered HTTP",
    "http-tuned":"Tuned HTTP",
    "live-s3":"Direct HTTPS · public S3",
    "discrete-center":"Pixel center",
    "discrete-touch":"All touched",
    "discrete-hybrid":"QGIS hybrid",
    "belgium-compute":"Established suite, compute",
    "belgium-process":"Established suite, process",
}
SHORT = {
    "three":"3 km radius","thirty":"30 km radius","drive":"12 road catchments","retail":"256 stores",
    "hex":"2,048 H3 cells","admin":"416 reporting areas","coast":"6 coastal districts",
    "boxes":"4,096 rectangles","landsat":"4 satellite bands","small":"10,000 zones","million":"1,000,000 zones",
}
FIELDS = {"sum":"Sum","sum_only":"Sum","median":"Median","quantile":"Weighted ranks",
          "percentiles":"Inverse CDF at 25%, 50%, 75% and 95%",
          "moments":"Mean, population variance and std. dev.","classes":"Majority, minority and variety",
          "shares":"Area share per land-cover code","weighted":"Weighted sum and mean",
          "range":"Count, min, max","standard5":"Sum, count, mean, min, max","many":"Mean, min, max"}
VIEWS = ("cells","pairs","costs","all_in")
FIRST = ("series","case","raster","cpus","boundary","engine","target","rival","alternative","semantics",
         "stage","verdict","eligible","status","reason","ratio","pointwise","simultaneous","ms","n")


def label(cell):
    name = cell["case"]
    if cell.get("boundary") == "reuse":
        return dict(label=f"{cell['calls']} calls · {CASES[name]['label']}", zones=cell["zones"],
                    bands=1, profile="sum", mode="sequence")
    if name in ("million","small"):
        return dict(label=SHORT[name]+" on synthetic hills",zones=1_000_000 if name=="million" else 10_000,
                    bands=1,profile="many",mode="batch")
    if name in CASES:
        case = CASES[name]
        return dict(label=case["label"],zones=case["count"],bands=MANIFEST["rasters"][case["raster"]]["bands"],
                    profile=case["stats"],mode=case["mode"])
    return {k:cell[k] for k in ("label","zones","bands","profile","mode")}


def pack(rows):
    """Use column names once but preserve numbers as numbers and missing data as null."""
    keys = {k for row in rows for k in row}
    header = [k for k in FIRST if k in keys]+sorted(keys-set(FIRST))
    return dict(columns=header,rows=[[r.get(k) for k in header] for r in rows])


def compact(item):
    return json.dumps(item,ensure_ascii=False,allow_nan=False,separators=(",",":"))


def display_data(data):
    series = {}
    content = {name:[] for name in VIEWS}
    for report in data["series"]:
        series[report["name"]] = {k:v for k,v in report.items()
                                   if k not in (*VIEWS,"indexes","cases","digests","confirmation","commit")}
        for c in report["cells"]:
            must(c["raster"] in RASTERS and c["boundary"] in BOUNDARIES,"Unknown labels")
            info = label(c)
            must(info["profile"] in FIELDS,"Unknown metric")
            content["cells"].append(dict(c,**info,**thread_columns(report["study"],c)))
        for name in VIEWS[1:]:
            content[name].extend(report[name])
    nested = [s for s in data["series"] if s["study"]=="nested"]
    by_size = []
    if nested:
        from nested import contrasts
        report, = nested
        by_size = list(contrasts(report,ROOT/report["source"]))
    return dict(candidate=data["candidate"],reserved=REG["primary"],pending=data["pending"],series=series,
                scaling=pack(by_size),
                methods=lookup(),host_answers=pack(host_checks(data)),release=data["candidate"]==CANDIDATE,
                recheck=data.get("recheck",False),
                strongest=pack(strongest(data["decisions"])),
                payback=pack(payback(data)),
                datasets=RASTERS,clocks=BOUNDARIES,short=SHORT,metrics=FIELDS,decisions=pack(data["decisions"]),
                **{name:pack(rows) for name,rows in content.items()})


def csv_bytes(table):
    dest = io.StringIO(newline="")
    writer = csv.writer(dest,lineterminator="\n")
    writer.writerow(table["columns"])
    for row in table["rows"]:
        fields = []
        for v in row:
            if isinstance(v,(list,dict)):
                v = compact(v)
            if isinstance(v,str) and v.lstrip().startswith(("=","+","-","@")):
                v = "'"+v
            fields.append(v)
        writer.writerow(fields)
    return dest.getvalue().encode()


def gzip_bytes(raw):
    dest = io.BytesIO()
    with gzip.GzipFile(filename="",mode="wb",mtime=0,fileobj=dest) as stream:
        stream.write(raw)
    return dest.getvalue()


def process_controls(data,*,dashboard=False):
    """Keep process and cache diagnostics out of the registered decision family."""
    import reopens_review
    import batch_review
    def result(key,reader):
        if data.get("recheck"):
            return data["diagnostics"][key]
        return reader.analyze()
    reopens=result("reopens",reopens_review)
    batch=result("footprint",batch_review)
    panels=[("reopens",reopens,None,reopens["cells"]),
            ("reopen_pairs",reopens,None,reopens["pairs"]),
            ("footprint",batch,None,batch["cells"]),
            ("footprint_pairs",batch,None,batch["pairs"])]
    import band_review
    bands=result("bands",band_review)
    panels.extend(("band_"+k,bands,None,bands[k]) for k in ("cells","pairs","builds"))
    if not dashboard:
        import effects_review
        import import_review
        effects=result("effects",effects_review)
        imports=result("imports",import_review)
        panels.extend([("metadata",effects,"paired",effects["sidecars"]),
                       ("first_request",effects,None,effects["http"]["calls"]),
                       ("client_pool_pairs",effects,None,effects["http"]["new_over_default"]),
                       ("startup",reopens,None,reopens["controls"]),
                       ("imports",imports,None,imports["cells"]),
                       ("import_pairs",imports,None,imports["pairs"])])
    for tag,report,name,rows in panels:
        must(report["candidate"]==data["candidate"],"Unrelated diagnostic export")
        values=[]
        for r in rows:
            row=dict(r,run=report["run"],candidate=report["candidate"],reps=report["reps"])
            if name:
                row.update(row.pop(name) or {"verdict":"excluded"})
            values.append(row)
        yield tag,values


def write_exports(data,out):
    must(not data["pending"],"Incomplete study")
    out.mkdir(exist_ok=True,parents=True)
    (out/"study.json.gz").write_bytes(gzip_bytes((compact(data)+"\n").encode()))
    tables = display_data(data)
    for k in (*VIEWS,"decisions","strongest"):
        (out/(k+".csv")).write_bytes(csv_bytes(tables[k]))
    (out/"status.csv").write_bytes(csv_bytes(pack(list(counted(data)))))
    if (data["candidate"]==CANDIDATE and any(s["study"]=="million" for s in data["series"])) or (
            data.get("recheck") and any(s["study"]=="native-cli" for s in data["series"])):
        from cli_io import export_rows as io_rows
        import public_index
        import verification
        public_index.write(public_index.workers(data),out)
        verification.save(verification.load(data),out)
        import affine_review
        affine=data["diagnostics"]["affine"] if data.get("recheck") else affine_review.analyze()
        must(affine["candidate"]==data["candidate"],"Unrelated affine verification")
        for field in ("checks","disagreements"):
            attempts=[dict(run=affine["run"],candidate=affine["candidate"],**r) for r in affine[field]]
            if attempts:
                (out/("affine_"+field+".csv")).write_bytes(csv_bytes(pack(attempts)))
        (out/"cli_io.csv").write_bytes(csv_bytes(pack(list(io_rows(candidate=data["candidate"])))))
        for tag,rows in process_controls(data):
            (out/(tag+".csv")).write_bytes(csv_bytes(pack(rows)))
    cache = [s for s in data["series"] if s["study"]=="page-cache"]
    if cache:
        from page_cache import changes
        cold,warm = [ROOT/s["source"] for s in cache]
        (out/"input_cache.csv").write_bytes(csv_bytes(pack(list(changes(cold,warm)))))
    if tables["scaling"]["rows"]:
        (out/"scaling.csv").write_bytes(csv_bytes(tables["scaling"]))
    if tables["payback"]["rows"]:
        (out/"payback.csv").write_bytes(csv_bytes(tables["payback"]))
    dev=[s for s in data["series"] if s["study"]=="dev" and "worker_receipt" in s]
    if dev:
        from package_pairs import contrasts
        job,=dev
        (out/"package_pairs.csv").write_bytes(csv_bytes(pack(list(contrasts(job)))))
    from paired_clocks import compare as compare_clocks
    live, comparisons = compare_clocks(data)
    if live:
        (out/"live_calls.csv.gz").write_bytes(gzip_bytes(csv_bytes(pack(live))))
    if comparisons:
        (out/"clocks.csv").write_bytes(csv_bytes(pack(comparisons)))
    from public_calls import export_rows
    recovered=list(export_rows(data))
    if recovered:
        (out/"public_calls.csv.gz").write_bytes(gzip_bytes(csv_bytes(pack(recovered))))
    if any(s["study"]=="scale" for s in data["series"]):
        from public_scale import export_rows as scale_rows
        (out/"scale_calls.csv.gz").write_bytes(gzip_bytes(csv_bytes(pack(list(scale_rows(data))))))
    environments = {s["name"]:s["environment"] for s in data["series"]
                    if ("counter_run" in s or s["study"]=="scale") and "environment" in s}
    if environments:
        (out/"public_environments.json").write_text(json.dumps(environments,sort_keys=True,indent=2)+"\n")
    from belgium import direct_checks
    controls=list(direct_checks(data["series"]))
    if controls:
        (out/"belgium.csv").write_bytes(csv_bytes(pack(controls)))
        import belgian_calls
        calls=list(belgian_calls.export_rows(data))
        if calls:
            (out/"belgian_calls.csv.gz").write_bytes(gzip_bytes(csv_bytes(pack(calls))))
    formats = list(format_choices(data))
    if formats:
        (out/"formats.csv").write_bytes(csv_bytes(pack(formats)))
    from workload_mix import examples
    examples_by_reader = list(examples(data))
    if examples_by_reader:
        (out/"mixes.csv").write_bytes(csv_bytes(pack(examples_by_reader)))
    from mix_bounds import results as mix_results
    bounds = list(mix_results(data))
    if bounds:
        (out/"mix_bounds.csv").write_bytes(csv_bytes(pack(bounds)))
    # Keep a complete denominator. Resource counters, total-cost windows,
    # availability and wall-clock direction are distinct kinds of evidence.
    cases = list(external(data))
    for r in cases:
        r.update(speed_signal=faster(r),any_signal=advantage(r))
    (out/"tradeoffs.csv").write_bytes(csv_bytes(pack(cases)))
    arrivals = [s for s in data["series"] if s.get("study") in ("arrivals","zonal-arrivals")]
    if arrivals:
        from changing import prefix_results
        results = [r for s in arrivals for r in prefix_results(ROOT/s["source"])]
        (out/"arrivals.csv").write_bytes(csv_bytes(pack(results)))
    responses = [s for s in data["series"] if s.get("study")=="response"]
    if responses:
        from response import results as deliveries
        results = [r for s in responses for r in deliveries(ROOT/s["source"])]
        if results:
            (out/"responses.csv").write_bytes(csv_bytes(pack(results)))
    from session_review import recorded_prefixes
    prefixes=list(recorded_prefixes(data))
    if prefixes:
        (out/"sessions.csv").write_bytes(csv_bytes(pack(prefixes)))
    if data["decisions"]:
        if data.get("recheck"):
            from recheck import contrast
            from version_report import rows as versions
            revisions=contrast(data)
            (out/"versions.csv").write_bytes(csv_bytes(pack(versions(data))))
        else:
            from revisions import baseline, compare
            earlier = baseline()
            (out/"preliminary.csv").write_bytes(csv_bytes(pack(earlier)))
            revisions=list(compare(earlier,data["decisions"]))
        (out/"revisions.csv").write_bytes(csv_bytes(pack(revisions)))
        checks=diagnostics(data)
        (out/"replications.csv").write_bytes(csv_bytes(pack(list(replication_checks(data)))))
        if tables["host_answers"]["rows"]:
            (out/"host_answers.csv").write_bytes(csv_bytes(tables["host_answers"]))
        for name,group in (("sensitivity","pairs"),("answers","answers")):
            (out/(name+".csv")).write_bytes(csv_bytes(pack(checks[group])))


def html(data):
    from session_review import chart_groups, recorded_prefixes
    from workload_mix import workloads, LIMIT
    folder = ROOT/"dashboard"
    template = (folder/"index.html").read_text()
    observations = display_data(data)
    observations["sessions"] = chart_groups(recorded_prefixes(data))
    observations["mixes"] = list(workloads(data))
    observations["mix_limit"] = LIMIT
    observations["controls"]={}
    if (observations["release"] or observations["recheck"]) and observations["sessions"] and observations["scaling"]["rows"]:
        for tag,rows in process_controls(data,dashboard=True):
            if tag=="footprint_pairs":
                rows=[r for r in rows if r["comparison"]=="four_over_one"]
            observations["controls"][tag]=pack(rows)
        if observations["recheck"]:
            from version_report import rows as versions
            observations["controls"]["versions"]=pack(versions(data))
    parts = dict(styles=(folder/"styles.css").read_text(),app=(folder/"app.js").read_text(),
                 controls=(folder/"controls.js").read_text(),
                 scaling=(folder/"scaling.js").read_text(),
                 session=(folder/"sessions.js").read_text(), mix=(folder/"mix.js").read_text(),
                 data=compact(observations).replace("<",r"\u003c").replace(">",r"\u003e").replace("&",r"\u0026"))
    for name,value in parts.items():
        marker = "[["+name+"]]"
        must(template.count(marker)==1, "Missing template marker")
        template = template.replace(marker,value)
    return template


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--development",type=Path,help="Local test HTML only, clearly marked incomplete")
    args = p.parse_args()
    evidence = gather(args.development is not None)
    if args.development is not None:
        if args.development.resolve().is_relative_to(ROOT.parent.parent):
            p.error("Development builds must be outside the repository")
        args.development.write_text(html(evidence))
    else:
        write_exports(evidence, ROOT/"data/export")
        (ROOT/"dashboard.html").write_text(html(evidence))
