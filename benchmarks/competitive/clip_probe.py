"""Analytic screening of a two-band fractional clipping function in disposable PostGIS.

Download separately from the cited research repository at the stated commit.
Run inside postgres.sh. No third-party function source is redistributed.
"""
import argparse
import json
import math
import os
from pathlib import Path

from postgis import connect
from run import sha


SOURCE = ("https://github.com/Sustainscapes/Fractional-Raster-Vector-Clipping-Operator-for-Multiscale-Spatial-Analysis"
          "/blob/086f066738d78bb2f4b12ac974213b2978b67af6/Code/fractional_Raster_Vector_clip_Function.sql")
EXPECTED = "c7ced717aad4a8548d60c96a860ce65dd29aaf2d2547edf836727c41ac277010"
BOXES = {"inside one cell": (1.1,1.1,1.9,1.9), "full": (0.,0.,3.,3.),
         "no centers": (1.1,.4,1.2,2.8), "outer fragments": (.8,.7,2.1,2.2),
         "asymmetric": (.6,.2,2.8,2.4), "centered": (.3,.2,2.7,2.8)}
SQL = """
WITH a AS (
    SELECT ST_AddBand(ST_MakeEmptyRaster(3,3,0.,3.,1.,-1.,0.,0.,4326),'32BF'::text,10.,-9999.) AS r,
           ST_MakeEnvelope(%s,%s,%s,%s,4326) AS g
), b AS MATERIALIZED (
    SELECT raster_fractional_boundary_clip(r,g,0.0,true) AS clipped, r, g FROM a
)
SELECT
   (SELECT coalesce(sum(v*w),0) FROM unnest(
       ST_DumpValues(clipped,1,true),ST_DumpValues(clipped,2,true)
   ) AS pixels(v,w)),
   (SELECT coalesce(sum(v*w),0) FROM unnest(
       ST_DumpValues(r,1,true),ST_DumpValues(ST_IntersectionFractions(r,g),1,true)
   ) AS pixels(v,w))
FROM b
"""


def probe(conn, function):
    if sha(function) != EXPECTED:
        raise ValueError("Unexpected function text")
    conn.execute(function.read_text())
    cells = []
    for case, (l,b,r,t) in BOXES.items():
        expected = 10 * (r-l) * (t-b)
        values = conn.execute(SQL,(l,b,r,t)).fetchone()
        row = dict(case=case, bounds=[l,b,r,t], expected=expected)
        for key, value in zip(("clip", "native"), values, strict=True):
            row[key] = value
            row[key+"_ok"] = (value is not None and math.isfinite(value)
                              and abs(expected-value) <= 1e-5*max(1,abs(expected)))
        if not row["native_ok"]:
            raise ValueError("Unexpected result from independent native control")
        cells.append(row)
    return cells


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--function",type=Path,required=True)
    p.add_argument("--client",type=Path,required=True)
    p.add_argument("--out",type=Path,required=True)
    args = p.parse_args()
    connection, versions = connect(dict(client=args.client,socket=os.environ["BENCH_DB_SOCKET"]))
    with connection:
        data = dict(source=SOURCE,sha256=EXPECTED,versions=versions,probes=probe(connection,args.function))
    args.out.write_text(json.dumps(data, indent=2, allow_nan=False)+"\n")
    for item in data["probes"]:
        print(item["case"],item["expected"],item["clip"],item["native"])
