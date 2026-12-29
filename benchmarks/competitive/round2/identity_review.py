"""Audit SKZP file bytes and binding results without parsing any 64-bit key as a float."""
import base64
from collections import Counter
import json
from hashlib import sha256
import struct

import records as rec
from evidence import must
import plan_cases as c


def bytes_of(case):
    buf = base64.b64decode(case["file"],validate=True)
    must(buf[:8]==b"SKZP\x02\0\0\0" and len(buf)>40 and sha256(buf).hexdigest()==case["sha256"],
         "Unverified SKZP v2")
    return buf


def decode_integers(buf):
    # The integer witness contains one column, six fixed-width tag/value pairs.
    n = 9*c.N
    header = struct.pack("<II3sBI",1,3,b"key",0,n)
    must(buf[-n-len(header):-n]==header,"Unexpected column directory")
    raw = buf[-n:]
    ids = []
    for pos in range(0,n,9):
        tag = raw[pos]
        must(tag in (3,4),"Expected native signed or unsigned integer")
        ids.append(int.from_bytes(raw[pos+1:pos+9],"little",signed=tag==3))
    return ids


def verify_table(item,case):
    expected = c.expected(case)
    names = c.columns(c.fixture(case))
    must(item["names"]==item["info"]==names and item["bytes"]>0 and
         item["values"]==expected and all(list(row)==list(want) for row,want in
         zip(item["values"],expected,strict=True)),"Wrong column, type or row on "+case)
    # Equality alone conflates Python booleans and integers.
    for row,want in zip(item["values"],expected,strict=True):
        must(all(type(row[k])==type(want[k]) for k in names),"Changed attribute type")


def budgets(data,*,node=False):
    items = data["budgets" if node else "limits"]
    operations = ("make","load") if node else ("prepare","load","classmethod","native")
    events = Counter()
    for op in operations:
        entries = [r for r in items if r["op"]==op]
        value = "b" if node else "limit"
        ceiling = None if node else entries[0]["ceiling"]
        caps = ([0,1,-1,True,1.25,"4",c.CAP] if node else
                [0,1,ceiling-1,ceiling,c.CAP,-1,True,0.5,"1",65536])
        must(json.dumps([e[value] for e in entries])==json.dumps(caps),"Unexpected cap schedule")
        for entry in entries:
            b = entry[value]
            status = entry["status" if node else "reply"]
            if type(b) is not int or b<0:
                must("non-negative integer" in status.get("reason",""),"Invalid budget accepted")
                events["invalid"]+=1
            elif b==c.CAP or b==ceiling:
                must(0<status["bytes"]<=b and (node or status["bytes"]==entry["ceiling"]),"Bad admission")
                events["ok"]+=1
            else:
                must("budget" in status.get("reason","") and (node or b<entry["ceiling"]),"Too small accepted")
                events["tight"]+=1
            must(entry["after"]==data["before"],"New retained state after cap test")
    must(data["before"]==data["after"] and sum(events.values())==len(items),"Leaked plan or extra trials")
    return dict(events)


def score():
    meta,raw=rec.extra("round-identity")
    data=raw["results"]
    cases = data["cases"]
    must(data["image"]==sha256(c.image()).hexdigest() and cases.keys()==set(c.CASES),"Different fixture")
    hashes = {}
    for label,row in cases.items():
        native = bytes_of(row)
        hashes[label] = native[8:40].hex()
        want = c.expected(label)
        must(row["fresh"]==want,"Unexpected fresh table")
        for path in ("memory","disk","classmethod"):
            result = row[path]
            verify_table(result,label)
            must(result["keys"]==[list(r) for r in want],"Column order changed")
            if path!="memory":
                must(result["resaved"]==row["sha256"],"File changed on load and save")
    must(len(set(hashes.values()))==len(cases),"Same stored checksum on different attributes")
    ids = decode_integers(bytes_of(cases["int64"]))
    must(ids==c.WIDE,"Wrong signed/unsigned integer on disk")
    damage = data["damage"]
    must(set(damage)=={"checksum","attribute","last","version","session"} and
         all(r["error"]=="EngineError" for r in damage.values()) and
         all("checksum" in damage[k]["reason"] for k in ("checksum","attribute","last"))
         and "version" in damage["version"]["reason"] and "budget" in damage["session"]["reason"],
         "Missed a damaged or excessive file")
    verify_table(data["retry"],"base")
    verify_table(data["from_node"],"base")
    js = data["node"]
    must(js["fresh"]==c.expected("base"),"JS fresh disagreement")
    for path in ("memory","disk"):
        verify_table(js[path],"base")
    for label in ("base","rename","reverse","decimal"):
        verify_table(js["fromPython"][label],label)
    wide = js["fromPython"]["int64"]
    must(wide["names"]==wide["info"]==["key"] and wide["records"]==wide["columns"],"Different Node views")
    texts = [row["text"] for row in wide["records"]]
    must([row["key"] for row in wide["values"]]==texts and
         [row["sum"] for row in wide["values"]]==[r["sum"] for r in c.expected("int64")],
         "JS record export mismatch")
    collisions = [[i,j] for i,v in enumerate(texts) for j in range(i+1,len(texts)) if v==texts[j]]
    must(wide["unique"]==len(set(texts)),"Unexpected JS set size")
    return dict(source=meta["run"],checksums=hashes,cap_python=budgets(data),cap_node=budgets(js,node=True),
                version=js["version"],disk_keys=[str(n) for n in ids],node_keys=texts,node_unique=wide["unique"],
                collisions=collisions,issues=["Node loaded distinct integers as the same key"] if collisions else [])


if __name__=="__main__":
    print(json.dumps(score(),indent=2))
