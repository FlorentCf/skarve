"""Pin every retained comparison before its public follow-up job."""
import csv
import json
import sys
from revision import HERE, PREV, automatic
from gates import must, read_json
import layout_score060 as layout
from select516 import key, entry, store_rows

layout.automatic = automatic
TARGETS = (
    ("byte","last",1,"direct"), ("byte","spread",4,"direct"),
    ("noise","all",1,"direct"), ("noise","all",4,"direct"),
    ("noise","first",4,"direct"), ("noise","spread",4,"direct"),
    ("smooth","last",4,"default"), ("noise","last",4,"default"),
)


def targets():
    with (PREV/"ledger.csv").open(newline="") as file:
        old = {(r["case"],r["shape"],int(r["cpus"]),r["method"])
               for r in csv.DictReader(file) if r["regression"]=="True"}
    must(set(TARGETS)==old and len(old)==8,"Unexpected prior regressions")
    return [dict(case=k,shape=s,cpus=n,method=m,reference="rc-direct" if m=="direct" else "rc-skv")
            for k,s,n,m in TARGETS]


def selection(panel,rows):
    retained = {key(i) for i in read_json(PREV/f"signals-{panel}.json")}
    kept = [entry(r) for r in rows if r["panel"]==panel and
            (entry(r)["reference"].startswith("rc-") or r["slower_5"] or key(entry(r)) in retained)]
    keys = {key(i) for i in kept}
    must(retained<=keys and len(keys)==len(kept) and
         all(sum(k[-1]==ref for k in keys)==24 for ref in ("rc-skv","rc-direct")),
         "Missing or duplicate repeat")
    if panel=="belgium":
        must(all(item in kept for item in store_rows()),"Missing store controls")
    if panel=="unseen":
        must(all(item in kept for item in targets()),"Missing old loss")
    return kept


def grids():
    direct = read_json(PREV/"direct/signals-unseen.json")
    must(len(direct)==len({key(r) for r in direct})==24 and all(
         r["method"]=="direct" and r["reference"]=="rc-direct" for r in direct),"Wrong held-out grid")
    return direct,[dict(r,method="default",reference="rc-skv") for r in direct]


def save(path,rows):
    text = json.dumps(rows,allow_nan=False,indent=2)+"\n"
    if path.exists():
        must(path.read_text()==text,"Changed selection "+path.name)
    else:
        path.parent.mkdir(exist_ok=True)
        path.write_text(text)
    print(path.relative_to(HERE),len(rows))


if __name__=="__main__":
    for panel in sys.argv[1:]:
        if panel=="controls":
            save(HERE/"stores/signals-belgium.json",store_rows())
            for name,rows in zip(("direct","grid"),grids(),strict=True):
                save(HERE/name/"signals-unseen.json",rows)
            save(HERE/"targets.json",targets())
        else:
            must(panel in layout.d.BANDS,"Unknown grid")
            first = layout.panel_score(panel)
            save(HERE/f"signals-{panel}.json",selection(panel,first["cells"]+first["direct"]))
