import json
from pathlib import Path
import tempfile
import unittest

from agreement import ROOT
from evidence import analyze, cog_builds, expected_order, read_json, rows
import nested
from run import emit, sha


def fixture():
    receipt = read_json(nested.RECEIPT)
    build = ROOT/"data/build/build-tiles"
    tile = next(r for r in rows(build/"builds.jsonl") if r["raster"]=="pop.tif" and
                r["cpus"]==4 and r["rep"]==3)
    return dict(category="nested",cases=list(nested.DESIGN),boundary="warm-files",
                engines=nested.ENGINES,cpus=nested.BUDGETS,cache_mib=128,stage="secondary",
                pairs=13,cpu_ids=list(range(5)),commit="a"*40,holdout=sha(ROOT/"holdout.json"),
                registration=sha(ROOT/"registration.json"),reuse_index=4,
                indexes={"4/pop.tif.skv":"c"*64},cog_files={"4/pop.tif":tile["sha256"]},
                cog_builder=nested.COG_BUILDER,nested=receipt,reference={"retail":receipt["answers"]},
                inputs={k:dict(bytes=1024,sha256="b"*64) for k in nested.DESIGN})


def records(meta):
    for rep,w,j,cpu,k in nested.blocks(meta):
        count = nested.DESIGN[w]["count"]
        for i,e in enumerate(expected_order(meta,w,cpu,rep)):
            ms = (1+count)/cpu
            yield dict(workload=w,engine=e,cpus=cpu,rep=rep,size_order=j,cpu_order=k,order=i,
                       assigned_cpus=list(range(cpu)),observed_cpus=list(range(cpu)),
                       stage="secondary",planned=13,boundary="warm-files",status="ok",ok=True,
                       ms=ms,time_ms=ms,cpu_ms=cpu*ms,client_ms=ms+1,open_inputs_after=0,
                       check=dict(valid=True,slots=count,answer_sha256="b"*64,mismatches=0,
                                  max_scaled=0,max_abs=0,tighter=0,null_mismatches=0))


class Nested(unittest.TestCase):
    def test_balanced_orders_every_size_and_all_settings(self):
        meta = fixture()
        nested.verify(meta)
        for w in meta["cases"]:
            orders = [nested.orders(w,i) for i in range(1,14)]
            self.assertEqual(len(set(orders)),6)
            self.assertEqual(sorted(orders.count(o) for o in set(orders)),[2]*5+[3])
        self.assertEqual(sum(1 for _ in nested.check_schedule(meta,records(meta))),5670)

    def test_reject_changed_design_assignment_or_incomplete_round(self):
        m = fixture()
        for change in (dict(reuse_index=1),dict(cpus=[1,4]),dict(inputs={}),dict(cog_builder="2"*64)):
            with self.assertRaises(ValueError):
                nested.verify(dict(m,**change))
        first = next(records(m))
        for bad in (dict(size_order=-1),dict(cpu_order=13),dict(observed_cpus=[5]),dict(order=15)):
            with self.assertRaises(ValueError):
                next(nested.check_schedule(m,[dict(first,**bad)]))
        with self.assertRaises(ValueError):
            list(nested.check_schedule(m,[first]))
        self.assertTrue(cog_builds(ROOT/"data/build/build-tiles",m))
        with self.assertRaises(ValueError):
            cog_builds(ROOT/"data/build/build-tiles",dict(m,cog_builder="2"*64))

    def test_pairing_and_units(self):
        m = fixture()
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            (folder/"host.json").write_text(json.dumps(m))
            with (folder/"trials.jsonl").open("w") as stream:
                for r in records(m):
                    if (r["engine"]=="gdal-feature" and r["cpus"]==1 and
                            r["workload"]=="stores_1" and r["rep"]==3):
                        r.update(status="failed",ok=False)
                    emit(stream,r)
            s = analyze(folder)
            self.assertEqual(len(s["cells"]),405)
            self.assertEqual(sum(c["eligible"] for c in s["cells"]),404)
            series = list(nested.contrasts(s,folder))
            self.assertEqual(len(series),765)
            self.assertEqual(sum(not r["eligible"] for r in series),3)
            for r in series:
                if not r["eligible"]:
                    self.assertNotIn("throughput_ratio",r)
                    continue
                a,b = r["cpus_from"],r["cpus_to"]
                n,k = r["zones_from"],r["zones_to"]
                expected = b/a if r["comparison"]=="cpus" else (n+1)*2/(k+1)
                self.assertEqual(r["throughput_ratio"],expected)
                self.assertEqual(r["pointwise"],[expected,expected])
