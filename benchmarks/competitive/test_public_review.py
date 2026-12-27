from copy import deepcopy
from pathlib import Path
import gzip
import json
import tempfile
import unittest

from agreement import ROOT
from evidence import read_json
import public_review as review
from reproduce import SERIES, CANDIDATE


def fixture():
    name="zarr-http-v2"
    source=ROOT/"data/rc/measured"/name
    readings=gzip.decompress((source/"trials.jsonl.gz").read_bytes()).decode()
    text=(source/"host.json").read_text()
    table={"measured/"+name+"/trials.jsonl":readings,"measured/"+name+"/host.json":text}
    doc=dict(run=1,candidate=CANDIDATE,driver="c"*40,study="example",attempt=1,series=[name],
             programs={name:SERIES[name]["driver"]},
             binaries={"libraster_engine.so":read_json(source/"host.json")["library_sha256"]},
             files={"measured/"+name:dict(tag=name,records=len(readings.splitlines()),
                    host=review.digest(text.encode()),sha256=review.digest(readings.encode()))})
    table["receipt.json"]=json.dumps(doc)
    return table


def example(tables,parts=2):
    info,pages=review.encode(tables,1,CANDIDATE,parts)
    a=dict(id=1,conclusion="success",head_sha="c"*40,updated_at="2026-03-01",run_attempt=1,jobs=[
        dict(conclusion="success",name="locked-study",notices=[
            dict(title="Verified study",message="example "+CANDIDATE+" "+info["receipt"])])])
    b=dict(id=2,conclusion="success",created_at="2026-03-02",jobs=[])
    for part in range(parts):
        notes=[dict(title=review.HEADER,message=json.dumps(dict(info,part=part)))]
        for i,v in enumerate(pages):
            if i%parts==part:
                notes.append(dict(title=review.LABEL+str(i),message=v))
        b["jobs"].append(dict(conclusion="success",notices=notes[::-1]))
    return a,b


class RecordCopy(unittest.TestCase):
    def test_limit_covers_header_and_every_page(self):
        from unittest.mock import patch
        with patch.object(review,"PER_JOB",1):
            self.assertRaises(ValueError,review.encode,fixture(),1,CANDIDATE,1)
        self.assertLess(review.PER_JOB+1,50)
        self.assertLessEqual(review.PER_JOB,review.STEPS*review.PER_STEP)
        for count in (8,12):
            tables=fixture()
            a,b=example(tables,count)
            self.assertEqual(tables,review.recover(a,b,CANDIDATE))

    def test_roundtrip(self):
        tables=fixture()
        a,b=example(tables)
        self.assertGreater(len(b["jobs"][0]["notices"]),2)
        recovered=review.recover(a,b,CANDIDATE)
        self.assertEqual(tables,recovered)
        with tempfile.TemporaryDirectory() as d:
            target=Path(d)/"ledger"
            review.save(recovered,target)
            self.assertEqual(review.read_artifact(target,1,CANDIDATE),tables)
            self.assertRaises(FileExistsError,review.save,recovered,target)

    def test_complete_ordered_parts(self):
        a,b=example(fixture())
        for wrong in (dict(b,jobs=b["jobs"][:1]),dict(b,jobs=b["jobs"]*2),
                      dict(b,created_at="2026-02-01")):
            self.assertRaises(ValueError,review.recover,a,wrong,CANDIDATE)
        changed=deepcopy(b)
        changed["jobs"][0]["notices"].pop(0)
        self.assertRaises(ValueError,review.recover,a,changed,CANDIDATE)
        for key,new in [("id",3),("head_sha","a"*40),("run_attempt",2)]:
            self.assertRaises(ValueError,review.recover,dict(a,**{key:new}),b,CANDIDATE)
        a["jobs"][0]["notices"][0]["message"]+="x"
        self.assertRaises(ValueError,review.recover,a,b,CANDIDATE)

    def test_no_extra_files_no_digest_changes(self):
        original=fixture()
        self.assertRaises(ValueError,review.verify,dict(original,more="extra"),1,CANDIDATE)
        for k in ("host.json","trials.jsonl"):
            tables=deepcopy(original)
            tables["measured/zarr-http-v2/"+k]+=" "
            self.assertRaises(ValueError,review.verify,tables,1,CANDIDATE)
        data=json.loads(original["receipt.json"])
        data["files"]["../../outside"]=data["files"]["measured/zarr-http-v2"]
        original["receipt.json"]=json.dumps(data)
        self.assertRaises(ValueError,review.verify,original,1,CANDIDATE)
