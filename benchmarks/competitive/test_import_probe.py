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
