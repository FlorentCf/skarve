"""Verify attribution of HTTP controls separately from the query clock."""
import gzip
import json
import unittest

from agreement import CASES, MANIFEST, ROOT
from open_policy import NAMES, POLICIES, PROFILES, digest, intervals, options, summarize


def counts(n,body,heads=0):
    return dict(status_counts={206:n,**({200:heads} if heads else {})},total_requests=n+heads,
                get_requests=n,head_requests=heads,body_bytes=body)


class Opening(unittest.TestCase):
    def test_duplicates_and_nested_ranges(self):
        log = [("HEAD",None,False),("GET","bytes=0-9",True),("GET","bytes=8-12",True),
               ("GET","bytes=2-5",True),("GET","bytes=14-17",False)]
        stats = summarize(log,counts(4,23,1),18)
        self.assertEqual((stats["unique_bytes"],stats["duplicated"],stats["conditional_gets"]),(17,6,3))
        self.assertEqual(stats,summarize([log[0],*reversed(log[1:])],counts(4,23,1),18))

    def test_invalid_or_unaccounted_transfer(self):
        log = [("GET","bytes=0-10",False)]
        for size,receipt in [(10,counts(1,11)), (11,counts(1,10)), (11,counts(2,11)),
                             (11,dict(counts(1,11),status_counts={412:1}))]:
            self.assertRaises(ValueError,summarize,log,receipt,size)
        self.assertRaises(ValueError,summarize,[("GET",None,True)],counts(1,11),11)

    def test_defaults_are_explicitly_distinct(self):
        url = "http://127.0.0.1:8080/tif"
        self.assertEqual(options(url,"zonal_stats","url"),url)
        self.assertRaises(ValueError,options,url,"carve","url")
        self.assertNotIn("max_concurrency",options(url,"zonal_stats","baseline")["http"])
        self.assertEqual(options(url,"carve","baseline")["http"]["max_concurrency"],1)
        for key in ("table","source","tuned","gap32","gap256"):
            self.assertEqual(options(url,"carve",key),options(url,"zonal_stats",key))
        for kib in (32,256):
            self.assertEqual(POLICIES[f"gap{kib}"],dict(POLICIES["table"],coalesce_gap_bytes=kib<<10))

    def test_independent_union_and_wire_bytes_from_raw_ranges(self):
        root = ROOT/"data/definitions"
        trial = json.loads((root/"open_policy.json").read_bytes())["measurements"]
        ranges = json.loads(gzip.decompress((root/"open_ranges.json.gz").read_bytes()))
        self.assertEqual(set(ranges),{r["ranges_sha256"] for rows in trial.values() for r in rows})
        for case,rows in trial.items():
            size = MANIFEST["rasters"][CASES[case]["raster"]]["bytes"]
            for record in rows:
                reads = ranges[record["ranges_sha256"]]
                self.assertEqual(reads,sorted(reads))
                self.assertEqual(digest(reads),record["ranges_sha256"])
                self.assertEqual(digest(intervals(reads)),record["union_sha256"])
                self.assertEqual(len(reads),record["gets"])
                self.assertEqual(sum(r[2] for r in reads),record["conditional_gets"])
                events = {}
                for a,b,conditional in reads:
                    self.assertIs(type(conditional),bool)
                    self.assertTrue(0<=a<b<=size)
                    events[a] = events.get(a,0)+1
                    events[b] = events.get(b,0)-1
                previous = active = unique = wire = segments = 0
                for position,change in sorted(events.items()):
                    wire += (position-previous)*active
                    if active:
                        unique += position-previous
                    elif change>0:
                        segments += 1
                    previous,active = position,active+change
                self.assertEqual((unique,wire,segments,active),
                                 (record["unique_bytes"],record["body_bytes"],record["segments"],0))

    def test_request_count_changes_even_for_the_same_bytes(self):
        trial = json.loads((ROOT/"data/definitions/open_policy.json").read_bytes())["measurements"]
        counts = dict(three=(2,2),thirty=(3,3),landsat=(10,5),fragments=(145,217),stack=(124,521))
        for case,rows in trial.items():
            a,b = [r for r in rows if r["policy"]=="table"]
            self.assertEqual(a["union_sha256"],b["union_sha256"])
            self.assertEqual((a["gets"],b["gets"]),counts[case])
            self.assertEqual(a["duplicated"]+b["duplicated"],0)
        large, = [r for r in trial["fragments"] if r["api"]=="zonal_stats" and r["policy"]=="gap256"]
        self.assertEqual(large["duplicated"],3632758+2*148392)
        self.assertGreater(large["body_bytes"],MANIFEST["rasters"][CASES["fragments"]["raster"]]["bytes"])

    def test_original_and_controlled_settings_match(self):
        root = ROOT/"data/definitions"
        trial = json.loads((root/"open_policy.json").read_bytes())
        self.assertEqual(trial["library"],json.loads((root/"release.json").read_bytes())["libraster_engine.so"])
        self.assertEqual(trial["policies"],POLICIES)
        self.assertEqual(list(trial["measurements"]),list(NAMES))
        for name,rows in trial["measurements"].items():
            self.assertEqual([(r["api"],r["policy"]) for r in rows],PROFILES)
            self.assertEqual(len({r["answer_sha256"] for r in rows}),1)
            self.assertLess(max(r["max_scaled"] for r in rows),1e-12)
            for api,other in (("carve","source"),("zonal_stats","table"),("zonal_stats","url")):
                def counters(key):
                    r, = [r for r in rows if r["api"]==api and r["policy"]==key]
                    return {k:v for k,v in r.items() if k!="policy"}
                self.assertEqual(counters("baseline"),counters(other),name)
            for r in rows:
                self.assertEqual(r["unique_bytes"]+r["duplicated"],r["body_bytes"])
                self.assertEqual(r["conditional_gets"],r["gets"]-(r["first_method"]=="GET"))
                if r["policy"] in ("table","url","gap32","gap256"):
                    self.assertEqual(r["first_range"],"bytes=0-65535")
                    self.assertEqual(r["heads"],1)
                if r["policy"]=="source":
                    self.assertEqual(r["first_method"],"HEAD")
                    self.assertEqual(r["heads"],3)
