import unittest

from catalog import REPORT, SURVEY, read, render, validate


class ResearchTest(unittest.TestCase):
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
