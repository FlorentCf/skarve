"""Portable, offline reader for the experimental ledger. No third-party assets."""
from collections import defaultdict

from contract import encode, HERE, HEAD, BASE
from readers import guide
import targets
from evidence import must

SOURCE=HERE/"viewer"


def model(state,long_rows,windows=()):
    """Keep full numeric precision and only the fields used by the viewer."""
    records=[]
    for row in targets.combined(state):
        descriptive=row["scope"]=="pointwise"
        kind=row["pointwise_direction"] if descriptive and row["n"] else row["verdict"]
        bands=row.get("pointwise" if descriptive else "simultaneous") or [None,None]
        records.append([row[k] for k in ("panel","case","selection","cpus","target","rival","clock",
                                          "horizon","kind","scope","n","run")]+[
            row.get("target_ms"),row.get("rival_ms"),row.get("ratio"),*bands,kind,row["loss_over_5"],
            row.get("stage"),row.get("target_preparation_ms"),row.get("rival_preparation_ms"),
            row.get("reason"),row.get("conflict",False)])
    setups=[]
    for r in state["layouts"]:
        if not r["eligible"] or not r.get("direct_ms"):
            continue
        setups.append([r[k] for k in ("panel","case","selection","cpus","engine","build_ms","query_ms",
                                       "direct_ms","bytes","first","predictor","chunk_edge","payload_layout",
                                       "band_group","bands","run")])
    seq=defaultdict(list)
    for r in long_rows:
        key=f'{r["cpus"]}/{r["rival"]}'
        must(r["horizon"]==len(seq[key])+1,"Unordered trajectory data")
        seq[key].append([r[k] for k in ("target_ms","rival_ms","ratio","loss_over_5")])
    must(len(seq)>0 and all(len(v)==1024 for v in seq.values()),"Partial trajectory")
    must(len(setups)>0 and len(records)==len(state["comparisons"])+306,"Incomplete viewer")
    choices=[[r[k] for k in ("case","selection","cpus","engine","first","last")]
             for r in windows if r["panel"]!="indexes" and r["first"]]
    labels={r["rival"]:guide()[r["rival"]] for r in targets.combined(state) if r["kind"]=="external"}
    return dict(pairs=records,layouts=setups,trajectory=seq,windows=choices,readers=labels,head=HEAD,base=BASE)


def render(state,rows,windows=()):
    data=model(state,rows,windows)
    # The only dynamic HTML fragment is escaped JSON inside a non-executable script.
    serialized=encode(data).replace("<","\\u003c").replace(">","\\u003e").replace("&","\\u0026")
    page=(SOURCE/"template.html").read_text()
    for marker,body in (("STYLE",(SOURCE/"style.css").read_text()),("SCRIPT",(SOURCE/"app.js").read_text()),
                        ("DATA",serialized)):
        token="__"+marker+"__"
        must(page.count(token)==1,"Wrong insertion point")
        page=page.replace(token,body.rstrip())
    return page
