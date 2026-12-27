import unittest

from agreement import ROOT
from candidate import PRODUCTS
from evidence import read_json
from reproduce import CANDIDATE, PRELIMINARY
from shard_operations import EXTENTS, OPERATIONS, POLICIES, SELECTIONS, WINDOWS, exact, fixture


class ShardOperations(unittest.TestCase):
    def test_equal_analytic_sums_and_raw_windows_across_revisions(self):
        import hashlib
        data=fixture()
        truth=[exact(data,bounds) for bounds in EXTENTS]
        self.assertEqual(truth[0][0],float(data[0].sum(dtype="f8")))
        masks=[]
        for x,y,w,h in WINDOWS:
            digest=hashlib.sha256()
            for index in (1,0):
                digest.update(data[index,y:y+h,x:x+w].tobytes())
                digest.update(b"\xff"*(w*h))
            masks.append(digest.hexdigest())
        stores=[]
        for revision,name in [(PRELIMINARY,"initial"),(CANDIDATE,"release")]:
            pack=read_json(ROOT/f"data/definitions/shard_operations_{name}.json")
            self.assertEqual(pack["library_sha256"],PRODUCTS[revision]["local_artifacts"]["libraster_engine.so"])
            self.assertEqual(pack["expected"],truth)
            self.assertEqual(pack["values_sha256"],hashlib.sha256(data.tobytes()).hexdigest())
            stores.append([p["store"] for p in pack["checks"]])
            self.assertEqual([p["sharded"] for p in pack["checks"]],[False,True])
            for p in pack["checks"]:
                keys={(policy,op,selection) for policy in POLICIES for op in OPERATIONS for selection in SELECTIONS}
                for t in p["tests"]:
                    key=t["policy"],t["operation"],t["selection"]
                    self.assertIn(key,keys)
                    keys.remove(key)
                    a,b=t["calls"]
                    ref=masks if key[1]=="window" else truth
                    for r in (a,b):
                        self.assertEqual(r["answer"],[ref[i] for i in SELECTIONS[key[2]]])
                        self.assertEqual(r["total_requests"],r["get_requests"]+r["head_requests"])
                        self.assertEqual(r["total_requests"],sum(r["status_counts"].values()))
                    self.assertGreater(a["body_bytes"],0)
                    # Several decodes compete for the small cache with edge-only
                    # windows. Neither version guarantees that these will be retained.
                    if key[0]=="ordinary" or key[2]=="complete":
                        self.assertEqual(b["body_bytes"],0)
                    elif b["body_bytes"]:
                        self.assertGreater(b["get_requests"],0)
                self.assertFalse(keys)
        self.assertEqual(stores[0],stores[1])

    def test_request_limit_full_extent(self):
        early,rc=[read_json(ROOT/"data/definitions"/k) for k in ("shard_access.json","shard_access_release.json")]
        self.assertEqual(early["store"],rc["store"])
        self.assertEqual(early["expected"],rc["expected"])
        for source in (early,rc):
            self.assertEqual([(r["reader"],r["request_limit"]) for r in source["trials"]],
                             [("carve",None),("carve",14),("zonal_stats",None),("zonal_stats",14),("zarr-python",None)])
            for r in source["trials"]:
                if r["reader"]=="carve" and r["request_limit"]==14 and source is early:
                    self.assertTrue(r["queries"][0]["limit_reached"])
                    continue
                first,second=r["queries"]
                self.assertEqual(first["sum"],source["expected"])
                self.assertEqual(second["sum"],source["expected"])
                if r["request_limit"]:
                    self.assertLessEqual(first["total_requests"],r["request_limit"])
                if r["reader"]!="zarr-python":
                    self.assertEqual(second["body_bytes"],0)
