"""Pack the verified comparisons and two raw correctness probes for offline inspection."""
import json

import records as rec
import check_step
from evidence import must
import measurements as m

COLUMNS=("scope","panel","case","cpus","target","rival","kind","clock","horizon","n","target_ms","rival_ms",
         "ratio","low","high","outcome","loss_over_5","stage","previous_ratio","previous_verdict","run")
COSTS=("build_ms","serialize_ms","validation_ms","load_ms","later_ms","retained_bytes","file_bytes")
HERE=rec.HERE/"viewer"


def step_data():
    raw=rec.extra("round-step")[1]["results"]["cases"]
    out={}
    for axis in check_step.AXES:
        for role in check_step.LEVELS:
            group=axis+"-"+role
            actual=raw[group]["trials"]["tif/1/fresh"]
            by_key={r["key"]:r for r in actual}
            for k in check_step.STEPS:
                row=[check_step.expected(role,"flat",k),*[by_key[mode+"-"+str(k)] for mode in check_step.MODES]]
                out[f"{group}-{k}"]=[[r[f] for f in check_step.FIELDS] for r in row]
    must(len(out)==144 and sum(t[0]!=t[3] for t in out.values())==24,"Wrong support witness")
    return out


def prices(result,admin):
    costs={}
    for panel in [*result["panels"].values(),admin]:
        for c in panel["cells"]:
            if not c["eligible"]:
                continue
            key="/".join(str(c[k]) for k in ("run","panel","case","cpus","engine"))
            must(key not in costs,"Repeated cell")
            costs[key]=[c.get(k) for k in COSTS]+[c.get("conversion_ms",c.get("setup_external_ms",0))]
    return costs


def model(result,admin,gates,diff):
    prior={m.key(r):r for r in diff}
    rows=[]
    for raw in result["primary"]["decisions"]+result["comparisons"]+admin["comparisons"]+result["conversion"]:
        row=dict(raw)
        limits=row.get("simultaneous") or row.get("pointwise") or [None,None]
        row.update(low=limits[0],high=limits[1],
                   outcome=row.get("pointwise_direction") if row["verdict"]=="descriptive" else row["verdict"])
        if row["scope"] in ("registered","specialist"):
            previous=prior[m.key(row)]
            row.update(previous_ratio=previous["previous_ratio"],previous_verdict=previous["previous_verdict"])
        rows.append([row.get(k) for k in COLUMNS])
    returned=rec.extra("round-identity")[1]["results"]["node"]["fromPython"]["int64"]["values"]
    bills={f"{r['case']}/{r['cpus']}/{r['rival']}":[r["query_ms"],r["target_preparation_ms"],
             r["ratio"],r["model_first"],r["observed_first"],r["observed_sustained"]]
           for r in result["conversion"] if r["n"]}
    return dict(bills=bills,sums=[r["sum"] for r in returned],columns=COLUMNS,rows=rows,prices=prices(result,admin),cost_names=(*COSTS,"conversion_ms"),
                steps=step_data(),ks=check_step.STEPS,fields=check_step.FIELDS,
                ids=gates["gates"]["skzp"],state=gates["state"],source=rec.SHA,
                registered=m.population(result),order=[*m.d.PRIMARY,*m.d.GRIDS])


def render(result,admin,gates,diff):
    payload=json.dumps(model(result,admin,gates,diff),ensure_ascii=False,allow_nan=False,
                       separators=(",",":")).replace("<","\\u003c")
    html=(HERE/"template.html").read_text()
    for marker,body in (("STYLE",(HERE/"style.css").read_text()),("SCRIPT",(HERE/"app.js").read_text()),
                        ("DATA",payload)):
        key="@@"+marker+"@@"
        must(html.count(key)==1,"Unexpected viewer template")
        html=html.replace(key,body.rstrip())
    return html
