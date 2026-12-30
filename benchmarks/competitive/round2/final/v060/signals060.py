"""Select all slower time signals, including observations with wide intervals."""
import json
import sys

from candidate060 import HERE
from layout_score060 import panel_score


def selected(panel):
    original = panel_score(panel)
    return [dict(case=r["case"],shape=r["shape"],cpus=r["cpus"],
                 method="default" if "reference" in r else "direct",
                 reference=r.get("reference","rc-direct"))
            for r in original["cells"]+original["direct"] if r["slower_5"]]


if __name__=="__main__":
    for panel in sys.argv[1:]:
        rows = selected(panel)
        path = HERE/f"signals-{panel}.json"
        text = json.dumps(rows, indent=2, allow_nan=False)+"\n"
        if path.exists():
            if text!=path.read_text():
                raise ValueError("Selection drift")
        else:
            path.write_text(text)
        print(panel,len(rows))
