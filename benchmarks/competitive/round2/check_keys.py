"""Replay the exact Node key collision from the archived Python-written files.

No Python Skarve package is needed. Supply a matching Node entrypoint to
run against a real binding or omit it to inspect the recorded Node output.
"""
from argparse import ArgumentParser
import base64
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import tempfile

import plan_cases as c

HERE=Path(__file__).resolve().parent


def inputs(root):
    data=json.loads((HERE/"public/round-identity/probes.json").read_bytes())["results"]
    image=c.image()
    if sha256(image).hexdigest()!=data["image"]:
        raise ValueError("Wrong TIFF")
    (root/"small.tif").write_bytes(image)
    for label in ("base","rename","reverse","decimal","int64"):
        rec=data["cases"][label]
        file=base64.b64decode(rec["file"],validate=True)
        if sha256(file).hexdigest()!=rec["sha256"] or file[:8]!=b"SKZP\x02\0\0\0":
            raise ValueError("Wrong native file")
        (root/(label+".skzp")).write_bytes(file)
    zones=c.fixture("base")
    opts=dict(include=c.columns(zones),crs=c.CRS,threads=1)
    (root/"portable.json").write_text(json.dumps(dict(zones=zones,opts=opts)))
    return data["node"]


def check(report):
    sets=report["fromPython"]
    expected=[str(k) for k in c.WIDE]
    if sets["decimal"]["values"]!=c.expected("decimal"):
        raise ValueError("Decimal string control did not survive")
    value=sets["int64"]
    if "error" in value:
        print("Integer file refused. Verify the reason and the binding contract.",value)
        return 2
    rows=value["values"]
    text=[r["key"] for r in rows]
    print("Node",report["version"],"with",value["unique"],"unique keys in",len(rows),"rows")
    print("File key | Node key | Sum")
    for old,row in zip(expected,rows,strict=True):
        print(old,"|",row["key"],"|",row["sum"])
    for kind in ("records","columns"):
        if [r["text"] for r in value[kind]]!=expected:
            return 1
    return int(value["unique"]!=len(expected) or text!=expected or rows!=c.expected("decimal"))


def main():
    parser=ArgumentParser(description=__doc__)
    parser.add_argument("binding",type=Path,nargs="?",help="absolute path to bindings/node/index.mjs")
    args=parser.parse_args()
    with tempfile.TemporaryDirectory() as work:
        root=Path(work)
        report=inputs(root)
        if args.binding:
            output=subprocess.check_output(["node",HERE/"identity.mjs",root,args.binding.resolve()],timeout=120)
            report=json.loads(output)
        else:
            print("Reading the archived evaluation")
        return check(report)


if __name__=="__main__":
    raise SystemExit(main())
