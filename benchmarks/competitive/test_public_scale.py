import json
from pathlib import Path
import tempfile
import unittest

import public_scale as scale
from public_integrity import expected
from test_scale_report import fixture


def example():
    meta,records = fixture()
    meta["scripts"] = scale.SCRIPTS
    for k in ("library","binary","meter","exact","gdal"):
        meta[k+"_sha256"] = "e"*64
    info = dict(driver="f"*40,engine=meta["commit"],library=meta["library_sha256"],
                packages=expected(False),python="3.12.16",rustc="1.98.1")
    paths = {k:"2"*64 for k in ("host.json","trials.jsonl")}
    return meta,records,info,"example CPU",paths


class PublicScale(unittest.TestCase):
    def test_roundtrip_every_slot_including_failures_and_absent_clocks(self):
        meta,records,*args = example()
        for row in records[:8]:
            row["status"] = "invalid"
            row["check"].update(valid=False,mismatches=1,first=[4242,"mean",1.1092384397829e17,None])
        records[13].pop("check")
        records[13].update(ok=False,status="timeout",error="Exit -14")
        records[14].pop("check")
        records[14].pop("ms")
        records[14].update(ok=False,status="unavailable",error="No successful warm-up",cpu_ms=None)
        notes = list(scale.pages(meta,records,*args))
        self.assertEqual(len(notes),32)
        m,r,_ = scale.recover(notes[::-1],meta["commit"],args[0]["driver"])
        self.assertEqual(m,meta)
        self.assertEqual(r,records)

    def test_wrong_setup_inputs_or_order(self):
        for field in ("order","scripts","country","missing"):
            with self.subTest(field=field),self.assertRaises(ValueError):
                meta,records,*rest = example()
                if field=="order":
                    records[0],records[1] = records[1],records[0]
                elif field=="scripts":
                    meta["scripts"] = {}
                elif field=="country":
                    meta["inputs"]["million"]["identity"]["grid"] = "0"*64
                else:
                    records.pop()
                list(scale.pages(meta,records,*rest))

    def test_bind_release_environment_and_all_values(self):
        args = example()
        notes = list(scale.pages(*args))
        header = args[0]["commit"],args[2]["driver"]
        for n in (notes[:-1],notes+notes[:1]):
            with self.assertRaisesRegex(ValueError,"duplicate"):
                scale.recover(n,*header)
        with self.assertRaisesRegex(ValueError,"driver"):
            scale.recover(notes,"e"*40,header[1])
        with self.assertRaisesRegex(ValueError,"driver"):
            scale.recover(notes,header[0],"0"*40)
        notes[-1]["message"] = notes[-1]["message"].replace("1618033988","1618033987")
        with self.assertRaisesRegex(ValueError,"checksum"):
            scale.recover(notes,*header)

    def test_no_private_paths_or_silent_field_loss(self):
        for msg in ("/workspace/private/example.txt",scale.ABSENT):
            with self.subTest(msg=msg),self.assertRaises(ValueError):
                args = example()
                args[1][0]["error"] = msg
                list(scale.pages(*args))

    def test_both_hosts_require_their_own_artifacts(self):
        args = example()
        notes = list(scale.pages(*args))
        jobs = [dict(name=f"holdout-replication ({i})",id=i,conclusion="success",notices=notes) for i in (1,2)]
        archives = [dict(name=f"holdout-replica-{i}",digest="sha256:"+"e"*64,size_in_bytes=65536)
                    for i in (1,2)]
        receipt = dict(id=45,conclusion="success",head_sha=args[2]["driver"],jobs=jobs,artifacts=archives)
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp)/"receipt.json"
            path.write_text(json.dumps(receipt))
            reports = scale.load(path,args[0]["commit"])
            self.assertEqual([s["name"] for s in reports],["gha-45-1","gha-45-2"])
            self.assertEqual([len(s["pairs"]) for s in reports],[26,26])
            archives.pop()
            path.write_text(json.dumps(receipt))
            with self.assertRaisesRegex(ValueError,"artifact"):
                scale.load(path,args[0]["commit"])
