import unittest

from agreement import ROOT
from decoded import ROSTERS, SCRIPTS, sha, verify
from decoded_api import typed_nodata, same_grid
from evidence import access_issue, expected_order, read_json
from method_index import lookup


def schedule(tag="decoded"):
    cases,engines=ROSTERS[tag]
    keys=read_json(ROOT/"data/definitions/planar.json")
    return dict(roster=tag,cases=cases,engines=engines,stage="secondary",cache_mib=128,
                pairs=13,cpus=[4] if tag=="decoded-r" else [1,4],category="decoded",boundary="decoded",
                scripts={p:sha(ROOT/p) for p in SCRIPTS},cpu_ids=[0,1,2,3,4],
                reference={k:keys[k]["sha256"] for k in cases})


class DecodedStudy(unittest.TestCase):
    def test_schedule_includes_all_array_options(self):
        for tag,width in (("decoded",21),("decoded-r",10),("decoded-five",16)):
            m=schedule(tag)
            verify(m)
            self.assertEqual(len(m["engines"]),width)
            self.assertLessEqual(set(m["engines"]),lookup().keys())
            self.assertEqual(len(set(expected_order(m,m["cases"][0],4,1))),width)
            for change in (dict(engines=m["engines"][:-1]),dict(cpus=[1]),dict(stage="primary"),
                           dict(cases=m["cases"][:1]),dict(scripts={}),dict(reference={}),
                           dict(boundary="resident"),dict(pairs=12)):
                self.assertRaises(ValueError,verify,dict(m,**change))

    def test_open_files_and_cpu_budget_invalidate_a_decoded_trial(self):
        meta=schedule()
        row=dict(cpus=1,assigned_cpus=[0],observed_cpus=[0],open_inputs_after=0,setup_rss_mib=125)
        self.assertIsNone(access_issue(meta,row))
        for key,bad in (("assigned_cpus",[1]),("observed_cpus",[]),("observed_cpus",[0,1]),
                        ("observed_cpus",None),("open_inputs_after",1),("open_inputs_after",None),
                        ("setup_rss_mib",0),("setup_rss_mib",None)):
            self.assertTrue(access_issue(meta,dict(row,**{key:bad})))

    def test_integer_sentinels_preserve_values(self):
        self.assertIs(type(typed_nodata(0.,"u")),int)
        self.assertEqual(typed_nodata(-32768.,"i"),-32768)
        self.assertRaises(ValueError,typed_nodata,-1.5,"i")
        self.assertIsNone(typed_nodata(None,"u"))
        self.assertEqual(typed_nodata(-1.5,"f"),-1.5)

    def test_validate_grid_in_pixel_units_at_both_ends(self):
        import math
        from types import SimpleNamespace
        shape=(1,2150,2444)
        grid=(28.861665831219995,0.00083333333,0.,-1.0483329931400078,0.,-0.00083333333)
        transform=SimpleNamespace(to_gdal=lambda:grid)
        def constructor(y=grid[3],dy=grid[5],b=grid[4]):
            return SimpleNamespace(shape=shape,transform=(*grid[:3],y,b,dy))
        self.assertTrue(same_grid(constructor(y=math.nextafter(grid[3],0.)),shape,transform))
        self.assertFalse(same_grid(constructor(y=grid[3]+1e-9),shape,transform))
        self.assertFalse(same_grid(constructor(dy=grid[5]+1e-14),shape,transform))
        self.assertFalse(same_grid(constructor(b=1e-15),shape,transform))
        self.assertFalse(same_grid(constructor(),(1,2444,2150),transform))
