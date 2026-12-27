import unittest
from collections import Counter

from catalog import REPORT, SURVEY, read, render, validate
from refresh_sources import identify,verify


class ResearchTest(unittest.TestCase):
    def test_upstream_recheck(self):
        projects=read(SURVEY/"catalog.json")["projects"]
        rows=read(SURVEY/"upstream.json")
        verify(projects,rows)
        self.assertEqual(Counter(x["channel"] for x in rows),dict(branch=109,tags=109,pypi=31,cran=8,crates=3))
        tags={r["project"]:r["tags"] for r in rows if r["channel"]=="tags"}
        self.assertIn("10.0.0",tags["orfeotoolbox/OTB"])
        self.assertIn("v4.4.3",tags["pcraster/pcraster"])
        one=next(x for x in rows if x["channel"]=="tags")
        for invalid in [dict(tags=["v1"]*101),dict(latest_public="v3",released_at=None)]:
            broken=[{**x,**invalid} if x is one else x for x in rows]
            self.assertRaises(ValueError,verify,projects,broken)
        latest={a["project"]:a["sha"] for a in rows if a["channel"]=="branch"}
        moved={p["name"] for p in projects if identify(p) and latest[identify(p)]!=p["development"]}
        self.assertEqual(moved,{"terra","Terrio","GRASS GIS","RustGIS","PostGIS Raster","Open Data Cube"})
        self.assertRaises(ValueError,verify,projects,rows[:-1])
        next(x for x in rows if x["channel"]=="crates")["checksum"]="a"*64
        self.assertRaises(ValueError,verify,projects,rows)

    def test_inventory(self):
        rendered = render()
        self.assertEqual(rendered, REPORT.read_text(encoding="utf-8"))
        entries = read(SURVEY/"catalog.json")["projects"]
        self.assertEqual(rendered.count("\n### ["), len(entries))
        self.assertEqual(set("ABCDEF"), {c for p in entries for c in p["classes"]})
        registered = {p["name"] for p in entries if p["status"] == "Primary"}
        self.assertEqual(registered, {"GDAL raster zonal-stats", "terra", "exactextract Python",
                                      "exactextractr", "Cogzilla", "Terrio"})

    def test_incomplete_or_unpinned_entries(self):
        searches = read(SURVEY/"searches.json")
        for field, value in (("assessment", ""), ("development", "main"), ("classes", ["A", "A"]),
                             ("source_url", "file:///example"), ("classes", ["C"])):
            dataset = read(SURVEY/"catalog.json")
            row = next(p for p in dataset["projects"] if p["status"] == "Primary")
            row[field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                validate(dataset, searches)
