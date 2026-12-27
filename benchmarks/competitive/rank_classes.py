"""Locate discrete changes at exact geometric ties, using per-cell mass readback."""
from __future__ import annotations

import argparse
from fractions import Fraction as F
import json
import os
from pathlib import Path
import tempfile

from rank_symmetry import cases, expected, fixture, masses, PERCENT, ring, VALUES
from run import sha


def quadrant(x, y):
    """SW, SE, NE, NW. Pixel (0, 0) is northwest, array row order."""
    return ((3,2),(0,1))[y >= 8][x >= 8]


def exact_cells(shape,w,h):
    """Orthant areas and inclusion-exclusion give the exact area in each unit cell."""
    pts = ring(shape,w,h)
    top = max(y for _,y in pts) - 8
    for y in range(16):
        for x in range(16):
            i = x-8 if x >= 8 else 7-x
            j = y-8 if y >= 8 else 7-y
            leg = h if y >= 8 else top
            if i>=w or j>=leg:
                yield F()
            elif shape == "box":
                yield F(1)
            else:
                def tail(a,b):
                    scale = max(F(),1 - F(a,w) - F(b,leg))
                    return F(w*leg,2) * scale**2
                yield tail(i,j)-tail(i+1,j)-tail(i,j+1)+tail(i+1,j+1)


def groups(cells):
    result = [F()]*4
    if len(cells) != 256:
        raise ValueError("Missing or extra pixels")
    for n,cell in enumerate(cells):
        if not 0 <= cell <= 1:
            raise ValueError("Invalid overlap")
        result[quadrant(n%16,n//16)] += F(cell)
    return result


def decide(weights):
    """No rounding between the recovered pixel weights and the final selections."""
    from itertools import accumulate
    total = sum(weights)
    cumulative = list(accumulate(weights))
    if total <= 0:
        raise ValueError("Expected positive coverage")
    ranks = [next(x for x,m in zip(VALUES,cumulative,strict=True) if 100*m >= p*total)
             for p in PERCENT]
    return [*ranks, VALUES[weights.index(max(weights))]]


def labeled(root, image, engine):
    """Give each cell its own category so the area can be inspected without summing it."""
    import numpy as np
    import rasterio

    path = root/"labels.tif"
    indexed = root/"labels.skv"
    with rasterio.open(image) as ds:
        profile = ds.profile
        values = ds.read(1).ravel()
    if any(v != VALUES[quadrant(i%16,i//16)] for i,v in enumerate(values)):
        raise ValueError("Quadrant values changed")
    with rasterio.open(path,"w",**profile) as ds:
        ds.write(np.arange(256,dtype="int16").reshape(16,16),1)
    with engine.infuse(path) as src:
        src.compile(str(indexed),chunk_edge=256,summaries=True)
    return path,indexed


def evaluate(src, labels, spec):
    pts = [[float(x),float(y)] for x,y in ring(*spec)]
    poly = dict(type="Polygon",coordinates=[pts+pts[:1]])
    opts = dict(category_values=list(VALUES),quantiles=[p/100 for p in PERCENT])
    ans = src.carve(poly,metrics=["count","sum","categories","majority","median","quantiles"],
                    **opts)["bands"][0]
    ranks = ans["quantiles"]
    shares = ans["categories"]
    outcomes = ranks["values"] + [ans["majority"]]
    median = src.carve(poly,metrics=["median"])["bands"][0]["median"]
    q = src.carve(poly,metrics=["quantiles"],quantiles=opts["quantiles"])["bands"][0]
    majority = src.carve(poly,metrics=["majority"],category_values=list(VALUES))["bands"][0]
    separate = q["quantiles"]["values"] + [majority["majority"]]
    cell_values = list(range(256))
    cells = labels.carve(poly,metrics=["categories"],category_values=cell_values)["bands"][0]["categories"]
    if (cells["values"]!=cell_values or shares["values"]!=list(VALUES)
            or ranks["probabilities"]!=opts["quantiles"] or ranks["method"]!="inverted_cdf"
            or ranks["exact_rank"] is not True or shares["tie_rule"]!="smallest_numeric_value"):
        raise ValueError("Output order or selection definition changed")
    actual_cells = cells["covered_cell_equivalents"]
    analytic = list(exact_cells(*spec))
    truth = groups(analytic)
    if truth != masses(*spec) or decide(truth)[:4] != expected(*spec):
        raise ValueError("Per-cell and quadrant calculations disagree")
    measured = groups(actual_cells)
    rows = [(n,v) for n,v in enumerate(actual_cells) if F(v)!=analytic[n]]
    return dict(truth=decide(truth),observed=outcomes,separate=separate,
                median=[ans["median"],median],sum=ans["fractional_sum"],
                count=ans["covered_cell_equivalents"],masses=shares["covered_cell_equivalents"],
                shares=shares["fractions"],readback=decide(measured),
                nearest=decide(groups([float(v) for v in analytic])),
                residual=[str(a-b) for a,b in zip(measured,truth,strict=True)],
                cell_changes=rows)


def probe(output):
    import skarve
    with tempfile.TemporaryDirectory() as tmp, skarve.Skarve() as engine:
        root = Path(tmp)
        image,_,indexed = fixture(root)
        named = labeled(root,image,engine)
        result = dict(library=sha(Path(os.environ["SKARVE_LIBRARY"])),
                      columns=["p25","p50","p75","p95","majority"], answers={})
        for i,path in enumerate((image,indexed)):
            with engine.infuse(path) as src, engine.infuse(named[i]) as labels:
                rows = {k:evaluate(src,labels,spec) for k,spec in cases().items()
                        if spec[0] not in ("rotate","reverse")}
                result["answers"][path.suffix[1:]] = rows
                print(path.suffix,len(rows),rows["diamond_2_5"],flush=True)
        output.write_text(json.dumps(result,allow_nan=False,separators=(",",":"))+"\n")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--output",type=Path,required=True)
    probe(p.parse_args().output)
