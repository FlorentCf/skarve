"""Freeze the union of the parent selection, all version pairs and new signals."""
import json
import sys
from revision import HERE, RETEST
import paired
from paired import key, entry, targets, grids, store_rows, layout, must, read_json
from select_retest import save


def selection(panel,rows):
    previous = {key(i) for i in read_json(RETEST/f"signals-{panel}.json")}
    chosen = [entry(r) for r in rows if r["panel"]==panel and (
              entry(r)["reference"].startswith("rc-") or r["slower_5"] or key(entry(r)) in previous)]
    keys = {key(i) for i in chosen}
    must(previous<=keys and len(keys)==len(chosen) and all(sum(k[-1]==ref for k in keys)==24
         for ref in ("rc-skv","rc-direct")),"Incomplete roster")
    if panel=="belgium":
        must(all(item in chosen for item in store_rows()),"Missing store controls")
    if panel=="unseen":
        must(all(item in chosen for item in targets()) and
             ("byte","spread",1,"default","band256") in keys,"Missing release checks")
    return chosen


paired.selection = selection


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
