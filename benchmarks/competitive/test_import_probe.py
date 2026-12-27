import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import import_probe as probe


class Design(unittest.TestCase):
    def test_schedule(self):
        for name in probe.INPUTS:
            plan=list(probe.schedule(name))
            self.assertEqual(len(plan),70)
            for i in range(14):
                group=[(j,k) for r,j,k in plan if r==i]
                self.assertEqual([j for j,k in group],list(range(5)))
                self.assertEqual({k for j,k in group},set(probe.STATES))
        self.assertNotEqual(list(probe.schedule("http")),list(probe.schedule("three")))

    def test_identical_payload_and_environment(self):
        args=probe.arguments(Path("/tmp/example"),"a"*40)
        case=probe.config(args,"skarve","three",4,"warm-files")
        ref,environment=probe.runtime(args,case)
        for state in probe.STATES:
            cmd,env=probe.command(args,case,state)
            self.assertEqual(env,environment)
            self.assertEqual(cmd[-1],ref[-1])
            self.assertEqual(json.loads(cmd[-1]),case)
            self.assertEqual("-S" in cmd,state=="minimal")
            self.assertEqual(cmd[-2],state)
            self.assertEqual(cmd[0],ref[0])
            self.assertTrue(Path(cmd[-3]).is_file())

    def test_failed_process_retained(self):
        from subprocess import CompletedProcess
        with tempfile.TemporaryDirectory() as d:
            args=probe.arguments(Path(d),"a"*40)
            case=probe.config(args,"skarve","admin",4,"warm-files")
            for code in (0,-11):
                result=CompletedProcess([],code,b'{"ok":false,"error_type":"ImportError"}')
                with patch("import_probe.subprocess.run",return_value=result):
                    item=probe.trial(args,case,"minimal",None,[],None)
                self.assertEqual((item["exit"],item["status"]),(code,"failed"))

class Review(unittest.TestCase):
    def test_timing_controls_and_inclusion(self):
        from import_review import summarize
        from agreement import CASES
        cpus=[0,1,2,3]
        rows=[]
        for name in probe.INPUTS:
            check=dict(valid=True,slots=CASES[name]["count"],mismatches=0,null_mismatches=0,
                       answer_sha256="b"*64,max_scaled=1e-10)
            for i,j,state in probe.schedule(name):
                imports={} if state in ("plain","minimal") else {state:"1"}
                row=dict(case=name,rep=i,order=j,state=state,exit=0,status="ok",ok=True,check=check,
                         cpus=cpus,site=state!="minimal",open_after=0,logical_read=0,physical_read=0,
                         ms=1 if state=="plain" else 0.5,rss_mib=2,cpu_ms=0.25,process_ns=2_000_000,
                         envelope_ns=1_000_000,preparation_ns=1_000,starting={},prepared=imports,
                         finished=imports)
                if name=="http":
                    row.update(to_first_ns=333_000,remaining_ns=667_000,method="GET",
                               network=dict(total_requests=1,head_requests=0,get_requests=1,body_bytes=10,
                                            status_counts={"206":1},emulated_rtt_ms=0))
                rows.append(row)
        cells,pairs=summarize(rows,cpus)
        self.assertEqual(len(cells),15)
        self.assertEqual(len(pairs),24)
        self.assertTrue(all(c["same_as_plain"]==13 for c in cells))
        self.assertTrue(all(r["ratio"]==(1 if r["clock"]=="process_ms" else .5) for r in pairs))
        self.assertRaises(ValueError,summarize,rows[::-1],cpus)
        self.assertRaises(ValueError,summarize,[dict(rows[0],to_first_ns=99),*rows[1:]],cpus)
        self.assertRaises(ValueError,summarize,[dict(rows[0],site=not rows[0]["site"]),*rows[1:]],cpus)
        item=next(r for r in rows if r["state"]=="pyproj")
        item["status"]="failed"
        cells,pairs=summarize(rows,cpus)
        self.assertEqual(sum(not c["eligible"] for c in cells),1)
        self.assertEqual(sum(r["n"]==0 for r in pairs),2)
