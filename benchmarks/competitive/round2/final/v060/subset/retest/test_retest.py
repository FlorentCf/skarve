"""Offline checks for the new oracle and the three-worker decision."""
from fractions import Fraction as Q
import itertools
import unittest

import revision
import span_oracle as oracle
import gates
import paired
from paired import key,margin,targets
import receipts


class Oracle(unittest.TestCase):
    def test_exact_area_and_support(self):
        rows = oracle.weights()
        self.assertEqual(len(rows),32)
        self.assertEqual(sum(map(len,rows)),30432)
        for width,cells in zip(oracle.LENGTHS,rows):
            self.assertEqual(len(cells),5*width)
            self.assertEqual(cells[-1],(383,383,Q(1)))
            self.assertEqual(sum(t[2] for t in cells),5*width)
        self.assertEqual(len(rows[17]),128*128)

    def test_exact_reflection(self):
        rows = oracle.weights()
        for center,pos in [(128,18),(256,24)]:
            for j in (0,2,4):
                first,second = rows[pos+j:pos+j+2]
                self.assertEqual(sorted((2*center-1-x,y,z) for x,y,z in first),sorted(second))
        for j in range(6):
            self.assertEqual([(x+128,y+128,z) for x,y,z in rows[18+j]],rows[24+j])

    def test_known_triangle(self):
        triangle = [(0,0),(24,0),(0,8)]
        self.assertEqual(oracle.area(triangle),Q(3,2))
        left = oracle.cut(triangle,0,8,False)
        self.assertEqual(oracle.area(left),Q(5,6))
        self.assertEqual(oracle.area(oracle.cut(triangle,0,8,True)),Q(2,3))
        self.assertEqual(oracle.area(oracle.cut(triangle,0,24,True)),0)

    def test_independent_layout(self):
        for w,h in itertools.product((511,512,513), repeat=2):
            for dtype,depth in (("float32",4),("int16",2),("int8",1),("uint8",1)):
                for n in (1,2,20):
                    expected = 128 if min(w,h)==513 and depth>1 and n>1 else 256
                    predictor = "none" if depth==1 else "byte_delta_v1"
                    self.assertEqual(revision.automatic(w,h,n,dtype),(expected,predictor))
                    self.assertEqual(revision.automatic(w,h,n,dtype,old=True),(256,predictor))

    def test_wrong_value_and_thread(self):
        image = ("uint8",2,False)
        ref = [[1,1,1,1,1,1]*2]
        rows = [[m,n,list(fields),[[1]*(2*len(fields))]]
                for m,n,fields in itertools.product(oracle.METHODS,(1,4),oracle.METRICS)]
        stats,_ = gates.span_score.compare(rows,image,ref)
        self.assertEqual((stats["wrong"],stats["by_cpu"]),(0,0))
        rows[0][3][0][-1] += 1e-14
        stats,_ = gates.span_score.compare(rows,image,ref)
        self.assertEqual((stats["wrong"],stats["by_cpu"]),(1,1))
        rows.pop()
        with self.assertRaises(ValueError):
            gates.span_score.compare(rows,image,ref)


class Protocol(unittest.TestCase):
    def test_archived_roster(self):
        self.assertEqual(len(receipts.TAGS),20)
        self.assertEqual(len(targets()),8)
        self.assertEqual(len(paired.grids()[0]),24)
        self.assertEqual(sum(len(gates.read_json(revision.PREV/f"signals-{p}.json"))
                             for p in paired.layout.d.BANDS),101)
        self.assertEqual(paired.layout.automatic(647,389,7,"float32")[0],256)
        self.assertEqual(paired.layout.automatic(2796,2286,20,"float32")[0],128)

    def test_worker_requirement(self):
        item=targets()[0]
        def decide(a,b,c):
            trials=[(a,1),(b,2),(c,3)]
            workers={str(i):([dict(**item,run=i,current_ms=1,reference_ms=1)],
                             [],{key(item):values}) for values,i in trials}
            return margin(item,workers,8)
        good = [Q(1)]*21
        bad = [Q(9,10)]*11+good[:10]
        self.assertTrue(decide(good,good,good)["cleared"])
        self.assertFalse(decide(good,good,bad)["cleared"])
        self.assertGreater(decide(good,good,bad)["lower"],20/21)
        close = [Q(20,21)]*7+good[:14]
        result = decide(close,close,close)
        self.assertTrue(all(w["passes"] for w in result["workers"]))
        self.assertFalse(result["cleared"])
        self.assertEqual(result["over"],0)
        # Equality is inside the historical equivalence band. Sign-off requires strict clearance.
        self.assertEqual(result["result"],"equivalent")
        beyond = [Q(19,20)]*7+good[:14]
        uncertain = decide(beyond,beyond,beyond)
        self.assertFalse(uncertain["cleared"])
        self.assertEqual(uncertain["result"],"inconclusive")
        with self.assertRaises((ValueError,AssertionError,RuntimeError)):
            decide(good,good,good[1:])


class Decision(unittest.TestCase):
    def test_intervals(self):
        from audit_pairs import estimate
        for n,m,rank in [(63,4,22),(63,8,21),(21,24,4),(61,3,21)]:
            data = [Q(i,100) for i in range(1,n+1)]
            _,a,b,_ = estimate(data,m)
            self.assertEqual((a,b),(data[rank-1],data[-rank]))
        for x,result in [(Q(20,21),"equivalent"),(Q(21,20),"equivalent"),
                         (Q(19,20),"loss"),(Q(106,100),"win")]:
            self.assertEqual(estimate([x]*63,8)[3],result)

    def test_layout_failure_is_separate(self):
        from stability_retest import annotate
        def comparison(ref,actual="band256",result="loss"):
            return dict(case="byte",shape="spread",cpus=1,target=actual,reference=ref,result=result)
        screen = [comparison("rc-skv"),comparison("band256"),comparison("delta128"),
                  comparison("auto"),comparison("delta256","delta256","equivalent")]
        index = [dict(paired.entry(r),blocks=r["reference"]=="auto") for r in screen]
        table = {"blocking_comparisons":1}
        annotate(index,screen,table)
        self.assertEqual([x["first_blocks"] for x in index],[True,True,False,False,False])
        self.assertEqual([x["repeat_blocks"] for x in index],[False,False,False,True,False])
        self.assertEqual(table,dict(blocking_comparisons=3,first_blocking=2,repeat_blocking=1))

    def test_source_can_block_without_trial_errors(self):
        import replay_retest as replay
        from unittest.mock import patch
        controls = dict(locked={},extra={},api={},remote={},errors=[])
        stores = dict(cleared=4,issues=[])
        targets = dict(cleared=8,issues=[])
        screens = {k:dict(issues=[]) for k in ("direct","grid")}
        core = dict(issues=[],admin_slower_over_5=[])
        def check(status):
            src = dict(status=status,issue="review")
            with patch.object(replay.prior,"decide",return_value=core):
                return replay.decide(controls,{},{},{},{},stores,targets,screens,
                                     {"blocking_comparisons":0},src)
        self.assertEqual(check("resolved")["verdict"],"GO")
        self.assertEqual(check("open")["verdict"],"HOLD")
        self.assertEqual(check("open")["issues"],["review"])
        screens["grid"]["issues"].append("both workers")
        self.assertEqual(check("resolved")["verdict"],"HOLD")
        self.assertEqual(check("open")["issues"],["both workers","review"])
        screens["grid"]["issues"].clear()
        targets.update(cleared=7,issues=["unresolved"])
        self.assertEqual(check("resolved")["issues"],["unresolved"])


class HttpRoster(unittest.TestCase):
    def test_fixed_edge_uses_a_separate_receipt(self):
        import contextlib
        import io
        import os
        from pathlib import Path
        import tempfile
        from unittest.mock import patch
        import public_record
        import public_review as review
        import record_fixed

        self.assertEqual(review.RELEASE_HTTP,("remote060","remote-repeat"))
        self.assertEqual(review.RETEST_HTTP,("remote-128",))
        self.assertEqual(len(review.ALL_PROBES),len(set(review.ALL_PROBES)))
        tag, = review.RETEST_HTTP
        folder = revision.HERE/"public"/tag
        actual = gates.read_json(folder/"receipt.json")
        payload = review.read_artifact(folder,actual["run"],revision.SHA)
        self.assertEqual(set(payload),{"receipt.json","probes.json"})
        env = dict(STUDY=tag,ENGINE_SHA=revision.SHA,GITHUB_SHA="a"*40,
                   GITHUB_RUN_ID="1",GITHUB_RUN_ATTEMPT="1")
        with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ,env):
            work = Path(tmp)
            binary = work/"engine/target/release"
            binary.mkdir(parents=True)
            for name in ("libraster_engine.so","skarve"):
                (binary/name).write_text("test marker")
            (work/"engine.sha").write_text(revision.SHA)
            (work/"probes.json").write_text('{"sample":true}')
            with patch.object(public_record.subprocess,"check_output",
                              side_effect=["a"*40,"rustc test"]), contextlib.redirect_stdout(io.StringIO()):
                record_fixed.record(work,work/"output",revision.SHA)
            copy = review.read_artifact(work/"output",1,revision.SHA)
            self.assertEqual(copy["probes.json"],(work/"probes.json").read_text())
            self.assertEqual(public_record.PROBE_STUDIES,review.PROBE_STUDIES)
            with self.assertRaises(ValueError):
                record_fixed.record(work,work/"other",revision.BASE)
            with patch.dict(os.environ,STUDY="remote-repeat"),self.assertRaises(ValueError):
                record_fixed.record(work,work/"other",revision.SHA)
            with patch.object(public_record,"record",side_effect=RuntimeError),self.assertRaises(RuntimeError):
                record_fixed.record(work,work/"other",revision.SHA)
            self.assertEqual(public_record.PROBE_STUDIES,review.PROBE_STUDIES)


if __name__=="__main__":
    unittest.main()
