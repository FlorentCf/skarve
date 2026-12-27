"""Exercise the paid TIFF comparison without using production timings as test answers."""
from copy import deepcopy
import json
import unittest

from agreement import ROOT
from costs import envelopes, format_choices
from population import digest, encode
from replications import STRIP_DRIVER, review, verify_strip_prices
from reproduce import CANDIDATE
from retile import SETTINGS
from run import sha
from strip_trials import CONVERSION, CPU, ENGINES, TILED
from transfer import CASES, HEADER, LOCK, PREFIX_COSTS, PROGRAM, SOURCES, checked_manifest


def fixture():
    inputs = json.loads(LOCK.read_bytes())
    original = checked_manifest(inputs)
    drivers = json.loads((ROOT/"data/definitions/public_drivers.json").read_bytes())[STRIP_DRIVER]
    program = dict(reference=inputs["references"], scripts=drivers, cases=list(CASES), engines=ENGINES,
                   cpus=[CPU], boundary="warm-files", cache_mib=128, stage="secondary", pairs=13,
                   module="e"*64, python="3.12.16", cogzilla="0.18.0", registration=sha(ROOT/"registration.json"),
                   gdal_lock=sha(ROOT/"env/gdal-linux-64.lock"), prefix_builds="b"*64, skv_builds="c"*64,
                   source=json.loads((ROOT/"env/sources.json").read_bytes())["cogzilla"]["sha256"])
    manifest_sha = digest(encode(original))
    meta = dict(program=drivers["retile.py"], settings=SETTINGS, cpus=[CPU], cpu_ids=list(range(CPU)),
                holdout=manifest_sha)
    setup = dict(files={f"{CPU}/{k}":"a"*64 for k in SOURCES}, builds="d"*64, conversion=meta,
                 prices=[[r, CPU, k, 21, 4000, "ok", 11.5, 333, 2245000, 0]
                         for k in SOURCES for r in (1, 2, 3)])

    def prices(ms, size):
        return "\n".join(f"{r} {CPU} {k} {ms} {size} ok" for k in SOURCES for r in (1, 2, 3))

    host = (f"Engine {CANDIDATE} • processor\nLibrary SHA-256 "+"d"*64+
            "\nHoldout SHA-256 "+manifest_sha+"\nTrials SHA-256 "+"e"*64+
            "\nIndex build\n"+prices(42,7000)+"\n"+PREFIX_COSTS+"\n"+prices(14,15000))
    notes = [dict(title="Replication host and build costs",message=host)]
    for title, body in ((HEADER, inputs), (PROGRAM, program), (CONVERSION, setup)):
        notes.append(dict(title=title, message=json.dumps(body, separators=(",",":"))))
    for case in CASES:
        lines = ["CPUs | configuration"]
        for key in ENGINES:
            ms = 1 if key=="prefix-direct-cog" else 3 if key=="skarve-skv" else 10
            lines.append(f"{CPU} | {key} | {ms} | 50 | 8 | 1e-10 | "+" ".join([str(ms)]*13))
        notes.append(dict(title="Holdout replication · "+case, message="\n".join(lines)))
    return original,setup,dict(id=20, conclusion="success", notices=notes)


class StripTest(unittest.TestCase):
    def test_compare_all_eighteen_paths_with_three_build_types(self):
        _,_,job = fixture()
        self.assertTrue(all(len(item["message"].encode())<3900 for item in job["notices"]))
        data = dict(review(job, 42, CANDIDATE, CASES, strips=True), study="strips")
        self.assertEqual(len(data["cells"]), 162)
        self.assertEqual(len(data["pairs"]), 432)
        self.assertEqual({(c["target"],c["bytes"]) for c in data["costs"]},
                         {("skarve-skv",7000),("prefix-map",15000),*((e,4000) for e in TILED)})
        options = list(envelopes(data))
        self.assertEqual(len(options), 9*10)
        self.assertTrue(all(len(c["priced_all"])==18 and not c["unpriced_all"] for c in options))
        decisions = list(format_choices({"series":[data]}))
        self.assertTrue(all(r["rival_cog"]=="prefix-direct-cog" for r in decisions))
        self.assertEqual(len(decisions), 9)
        self.assertRaises(ValueError, review, job, 42, CANDIDATE, CASES)

    def test_no_missing_or_changed_build(self):
        original,setup,_ = fixture()
        for fields in (dict(files={}), dict(prices=setup["prices"][:-1]),
                       dict(conversion=dict(setup["conversion"],cpus=[1])),
                       dict(conversion=dict(setup["conversion"],settings=dict(SETTINGS,compress="LZW"))),
                       dict(conversion=dict(setup["conversion"],holdout="b"*64))):
            self.assertRaises(ValueError,verify_strip_prices,dict(setup, **fields),original)
        for column, value in ((0,3),(1,1),(3,-1),(4,0),(5,"failed"),(6,None)):
            bad = deepcopy(setup)
            bad["prices"][0][column] = value
            self.assertRaises(ValueError,verify_strip_prices,bad,original)

    def test_missing_case_or_reader_invalidates_the_block(self):
        for trim in (False,True):
            _,_,job = fixture()
            if trim:
                last = job["notices"][-1]
                last["message"] = last["message"].rsplit("\n",1)[0]
            else:
                job["notices"].pop()
            self.assertRaises(ValueError, review, job, 42, CANDIDATE, CASES, strips=True)
