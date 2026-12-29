"""Reconstruct the supplemental schedules and check each slot, including warm-ups."""
from collections import Counter, defaultdict
from pathlib import Path
import math
import random
import re
from statistics import median
import sys

from contract import HEAD, BASE, HERE, TYPES, select, resolved
import design as d
import blocks
import indexes
import positions
import pip_readers
import positional_worker
from gate_review import authenticate
from agreement import CASES, FIELDS, ROOT, MANIFEST, REG, finite_number
from evidence import must, read_json
import band_probe
import changing
import grid_reference
import session_inputs

HEX = re.compile(r"[0-9a-f]{64}")
METHODS = {"plan","plan-skv","plan-disk","plan-cog"}
DISK = {"plan-disk","geohalo-npz"}
COSTS = ("build_ms","serialize_ms","validation_ms","load_ms")
EXTRA = ("native_build_ms","retained_bytes","file_bytes","side_bytes")
METER = ("cpu_ms","rss_mib","logical_read","physical_read","client_ms")
HORIZONS = {"fixed","arrivals"}


def cases(panel):
    if panel=="blocks":
        return blocks.CASES
    if panel=="indexes":
        return indexes.CASES
    return positions.CASES if panel=="positions" else d.CASES_BY_GROUP[panel]


def roster(panel,name,n):
    if panel=="blocks":
        return blocks.READERS
    if panel=="indexes":
        return indexes.readers(name)
    return positions.READERS if panel=="positions" else d.readers(panel,n)


def validate_sources(panel, meta, raw):
    if panel=="indexes":
        must(raw["panel"]==panel and raw["files"].keys()==set(indexes.FILES),"Wrong index roster")
        validate_sources("primary",meta,dict(raw,panel="primary"))
        return
    if panel=="positions":
        must(raw["panel"]==panel and set(raw["sources"])==set(positions.CASES)
             and raw["files"].keys()==set(positions.FILES), "Wrong recheck")
        for group,names in d.BANDS.items():
            subset={k:raw["sources"][k] for k in names}
            validate_sources(group,meta,dict(raw,panel=group,sources=subset))
            original=HERE/"public"/("next-"+group)/"probes.json"
            if original.exists():
                old=read_json(original)["sources"]
                for key,source in subset.items():
                    # GeoPackages can differ in SQLite timestamps. The geometry and
                    # ordered feature IDs are independently checked in stacks.py.
                    must(all(v==old[key][k] for k,v in source.items() if k!="zones"),
                         "Divergent recheck source "+key)
        return
    must(raw["panel"]==panel and set(raw["sources"])==set(cases(panel)), "Study identity")
    if panel=="blocks":
        must(raw["files"].keys()==set(blocks.FILES),"Wrong partition reader")
        for earlier in ("next-known","next-positions"):
            path=HERE/"public"/earlier/"probes.json"
            if path.exists():
                old=read_json(path)["sources"]
                for name,spec in raw["sources"].items():
                    must(all(v==old[name][k] for k,v in spec.items() if k!="zones"),"Different block source")
    refs = read_json(ROOT/"data/definitions/planar.json")
    ext = raw["extensions"]
    must(all(HEX.fullmatch(v) for v in ext.values()), "Unidentified library")
    if panel=="primary":
        must(raw["auxiliary"]==session_inputs.PAM,"Changed sidecar")
    if panel in ("fixed","sparse","arrivals"):
        must({"geohalo","extractrs"}<=ext.keys(), "Missing operators")
    if panel=="coverage":
        must({"original","current","cbr"}<=ext.keys() and
             meta["binaries"]["coverage_trials.so"]==ext["original"],"Changed coverage extensions")
    if panel=="sparse":
        must({"burn","parquet","controlledburn","pixtract"}<=ext.keys(), "Missing sparse build")
    if panel=="arrivals":
        must(raw["layers"]=={k:v["sha256"] for k,v in grid_reference.FILES.items()}
             and raw["zonal"]["source"]==changing.ZONAL_SOURCE and HEX.fullmatch(raw["zonal"]["installed"]),
             "Wrong layers or zonal binding")
    for name,i in raw["sources"].items():
        must(all(HEX.fullmatch(i[k]) for k in ("geometry","zones","raster","reference")), "Invalid input hashes")
        if panel=="unseen":
            must(i["reference"]==read_json(HERE/"transfer.json")[name]["reference"],
                 "GEOS and scalar reconstruction disagree")
            must((i["dtype"],i["bands"])==TYPES[name] and i["count"]==28 and i["fields"]==FIELDS["standard5"]
                 and i["source"]==name+".tif" and i["crs"]=="EPSG:3857","Unknown transfer")
            continue
        base = d.GRIDS[name] if panel=="arrivals" else name
        if panel in d.BANDS or panel=="blocks":
            case,grid,fields=band_probe.properties(name)
            answer=band_probe.references()[name]
        else:
            case = CASES[base]
            grid = MANIFEST["rasters"][case["raster"]]
            answer=refs[base]["sha256"]
            fields=FIELDS[case["stats"]]
        image=grid["sha256"]
        if panel=="arrivals":
            image=grid_reference.FILES[grid_reference.FIELDS[0]]["sha256"]
            answer=read_json(ROOT/"data/definitions/grid.json")["answers"][name]["sha256"]
        must(i["source"]==case["raster"] and i["raster"]==image and i["geometry"]==case["geojson_sha256"]
             and i["reference"]==answer and i["count"]==case["count"] and i["fields"]==fields
             and i["crs"]==grid["crs"] and i["bands"]==grid["bands"], "Different input for "+name)


def expected_builds(panel, sources):
    if panel=="arrivals":
        return
    for cpu in d.cpu_order(panel):
        seen=set()
        for name in cases(panel):
            spec=sources[name]
            key,n=spec["source"],spec["bands"]
            if key in seen:
                continue
            seen.add(key)
            for rep in range(1,d.BUILDS+1):
                order=indexes.order(key,cpu,rep) if panel=="indexes" else d.order(panel,key,n,cpu,rep)
                for pos,method in enumerate(order):
                    yield (key,cpu,rep,pos,method),spec


def median_or_peak(rows,k):
    values=[row[k] for row in rows if row.get(k) is not None]
    if len(values)==len(rows):
        return max(values) if k=="rss_mib" else median(values)


def summarize_builds(panel, spec, raw_rows, operators):
    batches=defaultdict(list)
    for (planned,i),row in zip(expected_builds(panel,spec),raw_rows,strict=True):
        src,cpu,rep,pos,method=planned
        recipes=indexes.recipes(src) if panel=="indexes" else d.recipes(panel,i["bands"])
        opts=recipes[method]
        must(tuple(row[k] for k in ("source","cpus","rep","order","key"))==planned
             and row["options"]==opts,"Wrong build order or recipe")
        batches[src,cpu,method].append(row)
        if row["status"]!="ok":
            continue
        if method in {"cog",*indexes.PREPARED}:
            must(panel=="indexes" and row["bytes"]>0 and HEX.fullmatch(row["sha256"]),
                 "Unverified prepared alternative")
            if method in indexes.PREPARED:
                must(HEX.fullmatch(row["meta_sha256"]),"No index metadata")
            continue
        expect=resolved(i["dtype"],opts,previous=method=="rc-skv")
        fields=row["fields"]
        must(row["actual"]==dict(expect,summaries_available=True) and fields["bands"]==i["bands"]
             and fields["byte_length"]==row["bytes"]>0 and fields["leaf_chunks"]>0
             and HEX.fullmatch(row["sha256"]) and HEX.fullmatch(fields["logical_digest"]),
             f"Unexpected layout for {src}/{method}: {row['actual']} expected {expect}")
    ordered = [(name,cpu,j) for name in d.SUMS for cpu in d.cpu_order(panel)
               for j in range(1,d.BUILDS+1)] if panel=="sparse" else []
    for (name,cpu,j),row in zip(ordered,operators,strict=True):
        must((row["case"],row["cpus"],row["rep"],row["engine"])==(name,cpu,j,"burn-parquet-index"),
             "Unexpected stored burn")
        if row["status"]=="ok":
            check=row["check"]
            must(check["valid"] and check["mismatches"]==0 and check["slots"]==spec[name]["count"]
                 and row["bytes"]>0 and HEX.fullmatch(row["sha256"]) and HEX.fullmatch(row["meta_sha256"]),
                 "Invalid BURN index")
        batches[name,cpu,row["engine"]].append(row)
    summary={}
    groups={}
    for (src,cpu,method),batch in batches.items():
        valid=all(row["status"]=="ok" for row in batch)
        item=dict(panel=panel,source=src,cpus=cpu,method=method,valid=valid,
                  statuses=dict(Counter(r["status"] for r in batch)))
        if valid:
            for r in batch:
                must(all(finite_number(r[k]) and r[k]>0 for k in ("ms","rss_mib","cpu_ms"))
                     and all(type(r[k]) is int and r[k]>=0 for k in ("physical_read","logical_read")),
                     "Invalid construction measurements")
            last=batch[-1]
            must(all(row.get("actual")==last.get("actual") for row in batch), "Unstable selector")
            item.update(**last.get("actual",{}), bytes=last["bytes"], retained_sha256=last["sha256"],
                        ms=median(r["ms"] for r in batch), samples_ms=[r["ms"] for r in batch],
                        **{k:median_or_peak(batch,k) for k in ("rss_mib","cpu_ms","logical_read",
                                                               "physical_read","logical_write")})
            if method in {"cog",*indexes.PREPARED}:
                must(all(r["sha256"]==last["sha256"] and r.get("meta_sha256")==last.get("meta_sha256")
                         for r in batch),"Unstable prepared input")
                item.update(options=last["options"],meta_sha256=last.get("meta_sha256"))
            if "actual" in last:
                ident=src,item["chunk_edge"]
                expected=groups.setdefault(ident,last["fields"]["logical_digest"])
                must(all(row["fields"]["logical_digest"]==expected for row in batch),
                     "Different logical data for the same source and tile width")
                item["logical_digest"]=expected
                for k in ("encoded_payload_bytes","physical_payloads","leaf_chunks"):
                    must(all(row["fields"][k]==last["fields"][k]>0 for row in batch),
                         "Unstable SKV payload layout")
                    item[k]=last["fields"][k]
        summary[src,cpu,method]=item
    return summary


def expected_rows(panel,sources):
    for cpu in d.cpu_order(panel):
        for name in cases(panel):
            n=sources[name]["bands"]
            for group in d.jobs(panel):
                selections=(positions.SHAPE,) if panel=="positions" else d.shapes("known" if panel=="blocks" else panel)
                for shape in selections:
                    workload=f"{name}-{shape}" if panel in ("positions","blocks") else d.label(group,name,shape)
                    stage=d.series(group)
                    count=d.reps(group)
                    boundary=d.boundary(group)
                    for rep in range(count+1):
                        seed=f"{REG['seed']}/{workload}/{boundary}/{cpu}/{stage}/{rep}"
                        order=list(roster(group,name,n))
                        random.Random(seed).shuffle(order)
                        for pos,key in enumerate(order):
                            yield (group,name,shape,cpu,key), (workload,cpu,rep,pos,key,stage,count,boundary)


def clock(r,panel):
    if panel in HORIZONS:
        return changing.prefix_times(r)
    return [r["time_ms"]]


def validate_schema(method,spec,shape,row):
    selected=select(spec["bands"],shape)
    grouped=method=="cogzilla-columns"
    names=row["output_names"]
    raw=[s for s in spec["fields"] if s!="mean"]
    mode,keys=positional_worker.ordered_keys(selected if grouped else selected[:1],raw,set(names))
    must(names==sorted(set(names)) and {"id",*keys}<=set(names) and row["column_mode"]==mode
         and row["api_calls"]==(1 if grouped else len(selected)), "Unverified column ordering")


def check_partition(name,n,shape,row):
    # Landsat spans 1060 interleaved strips. The stress image needs 36 tiles per band.
    windows=3 if name=="landsat" else 1
    calls=2 if name=="stack" and shape=="all" else windows
    must(row["source_windows"]==windows and row["zonal_calls"]==calls,"Unexpected block dispatch")
    if shape!="all":
        must(row["source_groups"]==[select(n,shape)]*windows,"Reordered or omitted band")


def validation(meta, panel, name, shape, cpu, method, spec, row):
    """Check all gate evidence. Failed or unsupported slots stay in the denominator."""
    if row["status"]!="ok" or row.get("ok") is not True:
        check=row.get("check",{})
        return row.get("error") or check.get("reason") or check.get("first") or row["status"]
    slots=spec["count"]*len(spec["fields"])*len(select(spec["bands"],shape))
    if panel in HORIZONS|{"bundle"}:
        slots*=4
    check=row["check"]
    must(check["valid"] and check["mismatches"]==check["null_mismatches"]==0 and check["slots"]==slots
         and 0<=check["max_scaled"]<=1e-5 and HEX.fullmatch(check["answer_sha256"]),
         f"Invalid check for {panel} {name} {method}")
    cold=panel=="startup"
    must(all(finite_number(row[k]) and row[k]>0 for k in ("client_ms","ms","time_ms","rss_mib"))
         and row["time_ms"]==row["client_ms" if cold else "ms"]
         and all(finite_number(row[k]) and row[k]>=0 for k in ("cpu_ms","logical_read","physical_read")),
         "Invalid timing or resource observations")
    if not cold:
        must(row["open_inputs_after"]==0 and row["assigned_cpus"]==meta["cpu_ids"][:cpu]
             and row["observed_cpus"] and set(row["observed_cpus"])<=set(row["assigned_cpus"]),
             "Unverified affinity or open files")
        if method in {"direct","rc-direct","direct-cog","rc-direct-cog",*METHODS,*d.recipes(panel,spec["bands"])}:
            must(row.get("mapped")== (BASE if method.startswith("rc-") else HEAD),
                 "Inconsistent measured library")
    if method in pip_readers.PIP:
        must(pip_readers.inspect(row) is None,"Unverified Rasterio configuration")
    if method in positions.OTHERS:
        validate_schema(method,spec,shape,row)
    if method==blocks.METHOD:
        check_partition(name,spec["bands"],shape,row)
    if method=="zonal-r":
        must(changing.weight_receipt(row),"Incomplete zonal-r")
    through=clock(row,panel)
    if panel=="fixed" or method in METHODS|set(d.REUSE):
        raw=row["through_ms"]
        must((panel=="bundle" or len(through)==len(raw)) and row["query_ms"]==raw[:-1]
             and 0<raw[-1]<=row["ms"], "Incomplete application costs")
    if method in METHODS|set(d.REUSE):
        must(0<row["build_ms"]<through[0] and sum(row.get(k,0) for k in COSTS)<through[0],
             "Omitted setup")
    if method in METHODS:
        must(row["retained_bytes"]>0 and row["native_build_ms"]>=0,"Missing retained memory")
    if method in DISK:
        must(all(row[k]>0 for k in (*COSTS,"file_bytes","side_bytes"))
             and all(HEX.fullmatch(row[k]) for k in ("file_sha256","side_sha256")), "Missing disk or load fee")
    return None


def build_key(spec,name,cpu,method):
    if method.endswith("-cog"):
        return spec["source"],cpu,"cog"
    if method=="burn-parquet-index":
        return name,cpu,method
    key="auto" if method in ("plan-skv","skarve-preload-skv") else method
    return spec["source"],cpu,key


def group_id(key, source):
    group,name,shape,cpu,method=key
    return dict(panel=group,case=name,selection=shape,cpus=cpu,engine=method,run=source)


def check_study(panel):
    meta,raw=authenticate("next-"+panel)
    validate_sources(panel,meta,raw)
    sources=raw["sources"]
    bills=summarize_builds(panel,sources,raw["builds"],raw["operators"])
    records=defaultdict(list)
    failed={}
    for (key,slot),row in zip(expected_rows(panel,sources),raw["trials"],strict=True):
        fields=("workload","cpus","rep","order","engine","stage","planned","boundary")
        must(slot==tuple(row[k] for k in fields),"Unexpected trial order or boundary")
        bad=validation(meta,*key,sources[key[1]],row)
        if bad:
            failed.setdefault(key,dict(rep=row["rep"],reason=bad))
        records[key].append(row)
    cells=[]
    clocks={}
    for key,batch in records.items():
        group,name,shape,cpu,method=key
        spec=sources[name]
        build=bills.get(build_key(spec,name,cpu,method))
        if build and not build["valid"]:
            failed.setdefault(key,dict(rep=None,reason="Incomplete build"))
        good=key not in failed
        cell=dict(**group_id(key,meta["run"]),eligible=good,planned=d.reps(group),
                  statuses=dict(Counter(r["status"] for r in batch)),first_failure=failed.get(key),
                  bands=select(spec["bands"],shape),features=spec["count"])
        if method in positions.OTHERS and "column_mode" in batch[0]:
            fields=("column_mode","output_names","api_calls")
            must(all(all(r[k]==batch[0][k] for k in fields) for r in batch if r.get("ok")),
                 "Non-deterministic naming")
            cell.update({k:batch[0][k] for k in fields})
        if good:
            rows=batch[1:]
            if method==blocks.METHOD:
                cell.update(source_windows=rows[0]["source_windows"],api_calls=rows[0]["zonal_calls"])
            horizons=[clock(r,group) for r in rows]
            cost=build["ms"] if build else 0
            samples=list(zip(*horizons,strict=True))
            values=[median(v) for v in samples]
            cell.update(ms=values[-1],medians_ms=values,setup_external_ms=cost,paid_ms=values[-1]+cost,
                        max_scaled=max(r["check"]["max_scaled"] for r in batch),
                        answers=len({r["check"]["answer_sha256"] for r in batch}),
                        **{k:median_or_peak(rows,k) for k in (*METER,*COSTS,*EXTRA)})
            if group in HORIZONS:
                step=[median(record[i]-record[i-1] for record in horizons) for i in range(1,4)]
                cell["increments_ms"]=step
                cell["first_apply_ms"]=median(record[0]-sum(r.get(k,0) for k in COSTS)
                                               for record,r in zip(horizons,rows,strict=True))
            clocks[key]=(horizons,cost)
        cells.append(cell)
    return dict(meta=meta,sources=sources,slots=len(raw["trials"]),build_slots=len(raw["builds"])+len(raw["operators"]),
                builds=list(bills.values()),cells=cells,clocks=clocks)


if __name__=="__main__":
    for panel in sys.argv[1:] or (*d.CASES_BY_GROUP,"positions","indexes","blocks"):
        if not (HERE/"public"/("next-"+panel)).exists():
            continue
        report=check_study(panel)
        print(panel,report["slots"],len(report["cells"]),Counter(row["eligible"] for row in report["cells"]))
        print(Counter(r["engine"] for r in report["cells"] if not r["eligible"]))
