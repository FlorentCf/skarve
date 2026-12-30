"""Freeze and verify the full predeclared selection, independent of which worker was faster."""
import json
import sys

from candidate516 import OLD, HERE
from review516 import must, read_json
import layout_score060 as layout

PRIMARY = (("last",1),("last",4),("first",4),("spread",4))
STORES = "brussels_20_stores"
REPLICAS = ("fresh-stores-a","fresh-stores-b")
FIELDS = ("case","shape","cpus","method","reference")


def store_rows():
    return [dict(case=STORES,shape=s,cpus=n,method="default",reference="rc-skv")
            for s,n in (*PRIMARY,("all",1),("all",4))]


def key(row):
    return tuple(row[k] for k in FIELDS)


def entry(row):
    return dict(case=row["case"],shape=row["shape"],cpus=row["cpus"],
                method="default" if "reference" in row else "direct",
                reference=row.get("reference","rc-direct"))


def selection(panel,rows):
    previous = {key(i) for i in read_json(OLD/f"signals-{panel}.json")}
    must(len(previous)=={"known":3,"belgium":14,"unseen":8}[panel],"Incomplete old set")
    result = []
    for r in rows:
        if r["panel"]!=panel:
            continue
        item = entry(r)
        if item["reference"]=="rc-skv" or r["slower_5"] or key(item) in previous:
            result.append(item)
    keys = {key(i) for i in result}
    must(previous<=keys and len(keys)==len(result) and sum(k[-1]=="rc-skv" for k in keys)==24,
         "Missing or duplicate repeat")
    if panel=="belgium":
        must(all(item in result for item in store_rows()),"Missing store checks")
    return result


def freeze(path,rows):
    text = json.dumps(rows,allow_nan=False,indent=2)+"\n"
    if path.exists():
        must(path.read_text()==text,"Changed selection "+path.name)
    else:
        path.parent.mkdir(exist_ok=True)
        path.write_text(text)
    print(path.relative_to(HERE),len(rows))


if __name__=="__main__":
    for panel in sys.argv[1:]:
        if panel=="stores":
            freeze(HERE/"stores/signals-belgium.json",store_rows())
            continue
        must(panel in layout.d.BANDS,"Unknown grid")
        first = layout.panel_score(panel)
        freeze(HERE/f"signals-{panel}.json",selection(panel,first["cells"]+first["direct"]))
