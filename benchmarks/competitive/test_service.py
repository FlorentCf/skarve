from unittest import TestCase
import json

import shapely
from sabre import requests_for
from evidence import access_issue


class Service(TestCase):
    def test_lossless_multiring_body(self):
        polygon = shapely.box(43.010100012345,11,45,13).difference(shapely.box(44,12,44.1,12.1))
        shape = shapely.MultiPolygon([polygon,shapely.box(46,8,47,9)])
        features = [dict(properties=dict(zone_id="a"),geometry=shapely.geometry.mapping(shape))]
        (key,body), = requests_for("/path/to/pop.tif",features)
        self.assertEqual(key,"a")
        params = json.loads(body)
        self.assertEqual(params["url"],"file://pop.tif")
        self.assertTrue(shapely.equals_exact(shape,shapely.from_wkt(params["polygon"]),0))

    def test_request_count_is_observed(self):
        meta = dict(boundary="persistent")
        row = dict(engine="sabre",workload="visit",service_requests=25,
                   service_request_bytes=18,service_response_bytes=12,server_rss_mib=1)
        self.assertIsNone(access_issue(meta,row))
        row["service_requests"] = 1
        self.assertIsNotNone(access_issue(meta,row))
