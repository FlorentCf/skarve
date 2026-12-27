from contextlib import redirect_stdout
from copy import deepcopy
from io import StringIO
import json
from pathlib import Path
import re
import tempfile
import unittest
from unittest.mock import patch

from agreement import ROOT
from evidence import read_json
import public_ledger as ledger
from reproduce import CANDIDATE
from run import sha
from test_public_review import example, fixture


def runs(**changes):
    tables=fixture()
    meta=json.loads(tables["receipt.json"])
    meta.update(cpu_model="Model",cpu_ids=list(range(4)),rust="rustc 1.98.1 (fixture)",
                python="3.12.16",holdout=sha(ROOT/"holdout.json"),registration=sha(ROOT/"registration.json"))
    meta["binaries"]["skarve"]="d"*64
    meta.update(changes)
    tables["receipt.json"]=json.dumps(meta)
    a,b=example(tables)
    for obj in (a,b):
        obj.update(path=".github/workflows/benchmark-sota.yml",head_branch="codex/competitive-evaluation",
                   html_url=f"https://github.com/FlorentCf/skarve/actions/runs/{obj['id']}")
    a.update(artifacts=[dict(name="locked-study",digest="sha256:"+"d"*64,size_in_bytes=1)])
    return a,b


def fetch(root,**changes):
    with patch("public_ledger.action_data.capture",side_effect=runs(**changes)),redirect_stdout(StringIO()):
        ledger.fetch(1,2,CANDIDATE,root)


class StudyLedger(unittest.TestCase):
    def test_only_retry_input_transfer(self):
        from unittest.mock import Mock, call
        from urllib.error import HTTPError, URLError
        from public_inputs import download
        server = HTTPError("https://example.org",503,"busy",{},None)
        with patch("public_inputs.time.sleep") as delay, redirect_stdout(StringIO()):
            obtain=Mock(side_effect=[URLError("timeout"),server,True])
            self.assertTrue(download(obtain,"unchanged"))
            self.assertEqual(obtain.call_args_list,[call("unchanged")]*3)
            self.assertEqual(delay.call_args_list,[call(3),call(6)])
            for error in (ValueError("wrong digest"),HTTPError("https://example.org",404,"gone",{},None)):
                obtain=Mock(side_effect=error)
                self.assertRaises(type(error),download,obtain,"input")
                obtain.assert_called_once_with("input")
            obtain=Mock(side_effect=server)
            self.assertRaises(HTTPError,download,obtain,"input")
            self.assertEqual(obtain.call_count,4)

    def test_statistics_sidecar_has_no_added_metadata(self):
        from session_inputs import SIDE, PAM, ET
        self.assertEqual(sha(SIDE),PAM)
        doc=ET.parse(SIDE)
        self.assertEqual({tag.tag for tag in doc.iter()},{"PAMDataset","PAMRasterBand","Metadata","MDI"})
        self.assertTrue(all(k.attrib["key"].startswith("STATISTICS_") for k in doc.iter("MDI")))

    def test_published_rosters_are_registered_commands(self):
        from study import PUBLIC_STUDIES, RUNNERS
        from reproduce import SERIES
        text=(ROOT/"public_study.sh").read_text()
        plans=dict(re.findall(r"^    ([a-z0-9-]+)\)\n(?:        [^\n]*\n)*?        series=\(([^)]*)\)",text,re.M))
        for key,tags in PUBLIC_STUDIES.items():
            steps=plans[key].split()
            self.assertEqual([s for s in steps if s!="compile"],tags.split())
            self.assertEqual(steps[0]=="compile",key!="formats")
            for step in tags.split():
                self.assertEqual(RUNNERS[step],key)
                self.assertIn(step,SERIES)
        self.assertEqual(plans["family"].split(),["compile","primary","confirm"])
        self.assertEqual(plans["probes"],"")
        from public_review import DIAGNOSTICS
        self.assertIn("partitions",DIAGNOSTICS)
        self.assertEqual(plans["partitions"],"")
        self.assertIn("prefixes",DIAGNOSTICS)
        self.assertEqual(plans["prefixes"],"")
        from recheck import WORKERS
        for key,steps in WORKERS.items():
            self.assertEqual(plans[key].split(),steps.split())

    def test_public_rebuild_reproduced_all_eight(self):
        baseline=ledger.baseline()
        self.assertEqual(len(baseline),8)
        self.assertEqual(len(baseline["check_candidate"]["data"]["failures"]),34)

    def test_public_inputs_cover_every_locked_case(self):
        from agreement import CASES
        from reproduce import SERIES
        text=(ROOT/"public_study.sh").read_text()
        pattern=r"^    ([a-z0-9-]+)\)\n((?:        [^\n]*\n)*?)        series=\(([^)]*)\)"
        checked={}
        for key,options,tags in re.findall(pattern,text,re.M):
            declared=re.search(r"reference=\(([^)]*)\)",options)
            # With no --cases values the oracle builds every answer.
            refs=set(declared.group(1).split()) if declared else set(CASES)
            self.assertFalse(refs-CASES.keys(),key)
            required={case for tag in tags.split() for step in SERIES[tag]["steps"]
                      for group in re.findall(r" --cases (.*?)(?: --|$)",step) for case in group.split()}
            self.assertFalse(required-refs,key)
            checked[key]=required
        self.assertIn("retail",checked["zarr"])
        self.assertEqual(len(checked["family"]),9)

    def test_self_contained_copy(self):
        with tempfile.TemporaryDirectory() as temp:
            path=Path(temp)/"example"
            fetch(path.parent)
            self.assertEqual(ledger.validate(path,CANDIDATE)["study"],"example")
            self.assertEqual([len(x["notices"]) for x in read_json(path/"review.json")["jobs"]],[1,1])
            self.assertRaises(FileExistsError,fetch,path.parent)
            self.assertRaises(ValueError,ledger.validate,path,"f"*40)
            with (path/"measured/zarr-http-v2/host.json").open("a") as out:
                out.write("\n")
            self.assertRaises(ValueError,ledger.validate,path,CANDIDATE)

    def test_job_identity(self):
        a,b=runs()
        for source in (dict(a,head_branch="main"),dict(a,artifacts=[]),
                       dict(a,updated_at="2026-03-03"),dict(a,html_url=b["html_url"])):
            self.assertRaises(ValueError,ledger.job_info,source,b,CANDIDATE)
        for review in (dict(b,jobs=b["jobs"][:1]),dict(b,id=1),dict(b,conclusion="failure")):
            self.assertRaises(ValueError,ledger.job_info,a,review,CANDIDATE)
        changed=deepcopy(b)
        row=changed["jobs"][0]["notices"][-1]
        row["message"]=json.dumps(dict(json.loads(row["message"]),records=0))
        self.assertRaises(ValueError,ledger.job_info,a,changed,CANDIDATE)

    def test_refuse_wrong_protocol_or_machine(self):
        with tempfile.TemporaryDirectory() as temp:
            root=Path(temp)
            for change in (dict(registration="f"*64),dict(holdout="a"*64),dict(python="3.14.2"),
                           dict(rust="rustc 1.97.1"),dict(cpu_ids=[0,1,1,3]),dict(cpu_ids=[1,2,3])):
                self.assertRaises(ValueError,fetch,root,**change)
                self.assertEqual(list(root.iterdir()),[])
