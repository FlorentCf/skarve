"""Portable SKZP witnesses. Integer answers and feature IDs never pass through a float."""
from datetime import date, datetime, timezone
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from check_candidate import polygon, raster

ORIGIN = 1024
CRS = "EPSG:3857"
WIDE = [2**53, 2**53+1, 2**63+1, 2**63+2, -(2**63), 2**64-1]
NAMES = ["North", "Nord-β", "007", "水", "e\u0301", "é"]
N = len(WIDE)
CASES = ("base", "rename", "reverse", "rich", "int64", "decimal")
STATS = ["sum", "count"]
CAP = 32 << 20


def fixture(label):
    features = []
    for i, name in enumerate(NAMES):
        x, y = ORIGIN + 2*i, ORIGIN + 14
        f = polygon(name, [(x,y), (x+1,y), (x+1,y+1), (x,y+1)])
        attrs = f["properties"]
        if label == "rename":
            attrs["key"] = NAMES[{0:1, 1:0}.get(i, i)]
        elif label == "int64":
            attrs["key"] = WIDE[i]
        elif label == "decimal":
            attrs["key"] = str(WIDE[i])
        if label in ("int64", "decimal"):
            features.append(f)
            continue
        attrs.update(flag=(None, True, False)[i%3], index=i-1, weight=i+0.125,
                     note=None if i == 2 else "υ" * (i+1),
                     meta={"list":[False, None, i, "id"], "n":-i} if i%2 else [i, None, "✓"])
        if label=="rich":
            attrs.update(signed=-2**63+i, unsigned=2**64-1-i,
                         day=date(2026, 12, 12+i) if i else None,
                         instant=datetime(2026,12,10+i,6,5,4,123456,tzinfo=timezone.utc) if i!=1 else None)
        features.append(f)
    if label=="reverse":
        features.reverse()
    return dict(type="FeatureCollection", features=features)


def columns(zones):
    # Explicit selection differs from the property order.
    return list(reversed(zones["features"][0]["properties"]))


def image():
    return raster(list(range(256)), ORIGIN)


def plain(v):
    if isinstance(v,(date,datetime)):
        return {"type":type(v).__name__, "iso":v.isoformat()}
    if isinstance(v,dict):
        return {k:plain(x) for k,x in v.items()}
    if isinstance(v,(list,tuple)):
        return [plain(x) for x in v]
    return v


def expected(label):
    zones = fixture(label)
    rows = []
    for j,f in enumerate(zones["features"]):
        i = N-1-j if label=="reverse" else j
        row = {k:plain(f["properties"][k]) for k in columns(zones)}
        rows.append(dict(**row, sum=16+2*i, count=1))
    return rows
