"""Offline gate. Regenerate contact and class/rank references, score every public table."""
import json
import math
import sys

from contract import (HERE, HEAD, BASE, CPUS, LAYOUT_KEYS, SEED, SHAPES, TYPES, digest, options,
                      resolved)
sys.path.insert(0, str(HERE.parent))
from evidence import must, read_json
import contact_probe
import public_ledger
import rank_table
from legacy_checks import legacy

CONTROLS = {"fresh", "plan", "disk"}
BUDGETS = {f"{c}/{r}" for c in CPUS for r in ("tif", "skv")}


def authenticate(tag, *, check_files=True):
    path = HERE/"public"/tag
    meta = public_ledger.validate(path, HEAD)
    data = read_json(path/"probes.json")
    must(meta["study"] == tag and data["sha"] == HEAD and data["base"] == BASE and data["seed"] == SEED
         and data["binaries"] == {BASE: meta["binaries"]["previous.so"], HEAD: meta["binaries"]["libraster_engine.so"]},
         "Mixed candidates or driver")
    if check_files:
        must(data["files"] and all(digest((HERE/k).read_bytes()) == v for k, v in data["files"].items()),
             "Changed measurement protocol")
    return meta, data


def close(key, x, y):
    if x == y:
        return True
    if key.endswith("sum") and x is None and y == 0:
        return True
    if (not isinstance(x, (float, int)) or not isinstance(y, (float, int)) or
            key.endswith(("max", "min", "majority", "minority", "median", "p25", "p50", "p75", "p95"))):
        return False
    if key.endswith(("count", "weights")) and (x < 0 or bool(x) != bool(y)):
        return False
    return abs(x-y) <= 1e-9 * max(1., abs(y))


def compare(answer, expected, positional=False, exact=False):
    """IDs required for named results. Positional disk checks do not certify identity."""
    if not isinstance(answer, list):
        return dict(error=answer, wrong=len(expected))
    if len(answer) != len(expected):
        return dict(size=len(answer), wrong=len(expected))
    wrong = []
    for i, (row, want) in enumerate(zip(answer, expected, strict=True)):
        if positional and "zone_id" not in row:
            want = {k:v for k,v in want.items() if k != "zone_id"}
        if row.keys() != want.keys():
            wrong.append([i, "schema", list(row), list(want)])
            continue
        for key in want:
            match = row[key] == want[key] if exact else close(key, row[key], want[key])
            if not match:
                wrong.append([i, key, row[key], want[key]])
                break
    if wrong:
        return dict(wrong=len(wrong), first=wrong[0])


def cross(checked, key, table, expected, *, disk=False, exact=False):
    result = compare(table, expected, disk, exact)
    checked["queries"] += 1
    checked["rows"] += len(expected)
    if result:
        checked["issues"][key] = result


def group():
    return dict(queries=0, rows=0, issues={})


def contacts(data, tables):
    checks = group()
    checks["onsets"] = {}
    checks["boundary"] = {}
    for axis in ["x-"+s for s in contact_probe.GRIDS]+["y-shift"]:
        raw = data[axis]
        cfg = contact_probe.GRIDS[axis[2:]]
        _, x, y, size, step, last = cfg
        labels = [f"{k}_{j}" for k in contact_probe.VALUES for j in range(last+1)]
        must(raw["keys"] == labels and raw["grid"] == list(cfg) and set(raw["trials"]) == BUDGETS,
             "Unexpected contact sweep")
        threshold = math.floor(4*math.ulp(x+6*size)/step)
        for setting, rows in raw["trials"].items():
            must(set(rows)==CONTROLS, "Missing plan contact check")
            for mode, name in rows.items():
                tag = f"{axis}/{setting}/{mode}"
                table = tables[name]
                expected, onsets = [], {}
                for role, values in contact_probe.VALUES.items():
                    field = {"extreme":"max", "rank":"median", "masked":"mean"}[role]
                    start = len(expected)
                    if isinstance(table, list):
                        onsets[role] = next((i for i, row in enumerate(table[start:start+last+1])
                                              if row.get(field)==8192), None)
                    for i in range(last+1):
                        # At 4e6 the handoff specifies the exact snap point. Elsewhere four ULPs
                        # is an upper bound. Permit either supported or snapped within that band.
                        snapped = i <= threshold
                        if snapped and not axis.endswith("shift") and isinstance(table, list):
                            snapped = table[start+i].get(field) != 8192
                        ref = contact_probe.reference(values, 0 if snapped else i, step, size)
                        expected.append(dict(zip(contact_probe.FIELDS, ref), zone_id=f"{role}_{i}"))
                cross(checks, tag, table, expected, disk=mode=="disk")
                checks["onsets"][tag] = onsets
                if axis.endswith("shift") and isinstance(table, list):
                    for k in [0,4,5,22,23]:
                        masked = table[last+1+k]
                        rank = table[2*(last+1)+k]
                        summary = [masked.get(f) for f in contact_probe.FIELDS]+[rank.get("median")]
                        checks["boundary"].setdefault(str(k), []).append(summary)
                        ref = [*contact_probe.reference(contact_probe.VALUES["masked"], k if k>4 else 0, step, size),
                               8192 if k>4 else 7]
                        if summary != ref:
                            checks["issues"][f"{tag}/{k}"] = dict(observed=summary, expected=ref)
    return checks


def ties(data, tables):
    out = group()
    must(set(data) == {"all","single","weighted_all","weighted_single"}, "Changed rank schedules")
    for group_name, trials in data.items():
        must(set(trials)==BUDGETS, "Incomplete rank test")
        prefix = "weighted_" if group_name.startswith("weighted") else ""
        wanted = []
        for label, args in rank_table.cases().items():
            row = rank_table.reference(args)
            keys = rank_table.RANKS+rank_table.CLASSES
            if group_name.endswith("single"):
                keys, row = keys[-2:], row[-2:]
            else:
                masses = rank_table.masses(*args)
                row.extend(float(m/sum(masses)) for m in masses)
                keys += rank_table.FRACTIONS
            wanted.append(dict(zip([prefix+k for k in keys],row,strict=True),zone_id=label))
        for setting, trials_by_mode in trials.items():
            must(set(trials_by_mode)==CONTROLS, "Missing rank path")
            for mode, name in trials_by_mode.items():
                cross(out, f"{group_name}/{setting}/{mode}", tables[name], wanted, disk=mode=="disk")
    return out


def layers(data, tables):
    out = group()
    out["fresh_differences"] = []
    must(len(data["cases"])==21, "Unexpected number of changing layers")
    for key, case in data["cases"].items():
        wanted = tables[case["expected"]]
        must(len(wanted)==8, "Unexpected plan oracle")
        for c in CPUS:
            group_rows = case[str(c)]
            must(set(group_rows)==CONTROLS|{"dispatch"}, "Missing plan call")
            fresh = tables[group_rows["fresh"]]
            for mode, name in group_rows.items():
                tag = f"{key}/{c}/{mode}"
                answer = tables[name]
                cross(out, tag, answer, wanted, disk=mode=="disk")
                if isinstance(fresh,list) and compare(answer, fresh, mode=="disk", True):
                    out["fresh_differences"].append(tag)
    cross(out, "revisit", tables[data["after"]], tables[data["cases"]["reference.tif"]["expected"]])
    return out


def identity(data, tables):
    out = group()
    out["file_matches_renamed"] = data["original"]["file"]==data["renamed"]["file"]
    out["file_matches_reordered"] = data["original"]["file"]==data["reordered"]["file"]
    for name in ("original","renamed","reordered"):
        d = data[name]
        ref = tables[d["fresh"]]
        must(isinstance(ref, list) and len({r["zone_id"] for r in ref})==8, "Missing original IDs")
        for path in ("plan","disk"):
            cross(out, name+"/"+path, tables[d[path]], ref)
        must(not compare(tables[d["disk"]],ref,positional=True,exact=True), "Disk changed values or order")
        must("closed" in d["closed"].get("reason","").lower(), "Closed plan available")
    out["incompatibilities"] = data["binding"]
    out["damages"] = data["damage"]
    out["max_bytes"] = data["limit_kw"]
    must(data["before"]==data["after"], "Damaged plan kept session state")
    for mode in ("plan","disk"):
        checks = data["binding"][mode]
        must(set(checks)=={"rotation","ulp","reverse","shift","height","width","crs","overwrite"}
             and all("error" in r and ("prepared zones" in r["reason"] or "fixed when" in r["reason"])
                     for r in checks.values()), "Plan accepted an incompatible target")
    must(set(data["damage"])=={"short","version","magic","limit","payload","digest","trailing","truncated"}
         and all(r.get("error")=="EngineError" for r in data["damage"].values())
         and "memory budget" in data["damage"]["limit"]["reason"], "Missing disk guard")
    out["has_budget_parameter"] = "max_bytes" in data["prepare_params"]
    return out


def stacks(data, tables):
    out = group()
    out.update(verified=0, raw_samples=0, refusal={}, layout_errors={}, legacy=0)
    for kind, (dtype, n) in TYPES.items():
        spec = data["stack-"+kind]
        must(set(spec["outputs"])==set(options(n))|{"uncompressed","override","legacy","legacy_delta"},
             "Missing selector setting")
        for guard in ("budget", "unknown"):
            failed = spec[guard]
            if failed["partial"] or "error" not in failed["result"]:
                out["refusal"][f"{kind}/{guard}"] = failed
        for key, entry in {"source":dict(answer=spec["source"]), **spec["outputs"]}.items():
            prefix = f"{kind}/{key}"
            answer = entry["answer"]
            if answer is None or "error" in answer:
                out["issues"][prefix] = entry
                continue
            if key!="source":
                old = key.startswith("legacy")
                out["verified"] += 1
                out["legacy"] += int(old)
                wanted = resolved(dtype, entry["options"], previous=old)
                if answer["layout"] != wanted or (not old and entry["receipt"]!=wanted):
                    out["layout_errors"][prefix] = [entry["receipt"],answer["layout"],wanted]
            must(len(answer["types"])==n, "Missing bands")
            if answer["types"]!=["byte" if dtype=="uint8" else dtype]*n:
                out["issues"][prefix+"/types"] = answer["types"]
            if answer["metadata"]!=spec["source"]["metadata"]:
                out["issues"][prefix+"/metadata"] = answer["metadata"]
            if answer["read"]!=spec["raw"]:
                out["issues"][prefix+"/read"] = answer["read"]
            else:
                from contract import DIMS
                out["raw_samples"] += math.prod(DIMS)*n
            for c in CPUS:
                for shape in SHAPES:
                    name = f"{c}/{shape}"
                    cross(out, f"{prefix}/{name}", tables[answer["queries"][name]], tables[spec["oracle"][shape]])
    return out


def score(tag="next-gate"):
    meta, raw = authenticate(tag)
    data, tables = raw["results"],raw["tables"]
    must(all(k==digest(t) for k,t in tables.items()), "Table fingerprint")
    failed = {k:r for k,r in data.items() if "error" in r}
    must(not failed, f"Panel errors {failed}")
    cancel=data["cancel"]
    must(cancel["before"]==cancel["end"] and cancel["open"]==cancel["after"]
         and cancel["retained"]["resident_bytes"]>cancel["open"]["resident_bytes"]
         and "cancel" in cancel["call"]["reason"].lower()
         and tables[cancel["retry"]]==[dict(count=32640)]*2, "Cancellation or recovery changed")
    return dict(source=meta["run"], tables=len(tables), contacts=contacts(data,tables),
                ties=ties(data["ties"],tables), layers=layers(data["layers"],tables),
                identity=identity(data["identity"],tables), cancellation=data["cancel"],
                stacks=stacks(data,tables))


if __name__=="__main__":
    print(json.dumps(dict(locked=legacy(), experimental=score()), indent=2, allow_nan=False, sort_keys=True))
