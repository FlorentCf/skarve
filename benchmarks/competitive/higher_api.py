"""Translate compiled operation names into a shared zone-by-statistic table."""
from __future__ import annotations

import math

from higher import CODES
from worker import exact_api, extract_columns, gdal_api


def expand(codes, shares):
    """Match the category by identity, never by its position in a variable-length array."""
    if len(codes)!=len(shares) or len(set(codes))!=len(codes) or not set(codes)<=set(CODES):
        raise ValueError("Unexpected, duplicate or unpaired category")
    by_key = dict(zip(codes,shares))
    return [float(by_key.get(c,0)) for c in CODES]


def skarve(config):
    import skarve as sk
    n = config["bands"]
    names = {"variance":"var","stdev":"std"}
    fields = [names.get(f,f) for f in config["fields"]]
    keys = [f"band_{i+1}_{s}" if n>1 else s for i in range(n) for s in fields]
    if config["metrics_profile"]=="shares":
        fields = ["frac"]

    def run():
        table = sk.zonal_stats(config["zones"],config["raster"],fields,threads=config["cpus"],
                               weights=config.get("weight"),include=["zone_id"],output="records")
        if fields==["frac"] and any(set(r)!=set(keys)|{"zone_id"} for r in table):
            raise ValueError("Unexpected set of class fields")
        return *extract_columns(table,keys), []
    return run


def terrio(config):
    import terrio as te
    if config["metrics_profile"]=="shares":
        raise NotImplementedError("Unsupported full class shares in Terrio 0.15.0 zonal_stats")
    names = {"majority":"mode","stdev":"stddev"}
    fields = [names.get(f,f) for f in config["fields"]]
    bands = list(range(1,config["bands"]+1))
    keys = [f"raster1_b{i}_{s}" for i in bands for s in fields]

    def run():
        raster = config["raster"]
        weight = config.get("weight")
        if weight:
            # The two-path call rejects even identical inputs in 0.15.0 due to grid
            # rounding. Open the value grid lazily *inside* every timed call.
            raster = te.open_raster(raster,lazy=True)
        layer = te.zonal_stats(config["zones"],raster,stats=fields,bands=bands,
                               fractional=True,weights=weight)
        cols = layer.columns()
        return cols["zone_id"],[cols[k] for k in keys],[]
    return run


def api(config):
    profile = config["metrics_profile"]
    engine = config["engine"]
    if engine.startswith("skarve"):
        direct = skarve(config)
    elif engine=="terrio":
        direct = terrio(config)
    else:
        gdal = engine.startswith("gdal-")
        fields = ["mode" if gdal and f=="majority" else f for f in config["fields"]]
        if profile=="shares":
            fields = ["unique","frac"]
        direct = (gdal_api if gdal else exact_api)(dict(config,fields=fields))
        if profile=="shares":
            def pivot():
                ids,(codes,shares),_ = direct()
                if len(codes)!=len(shares):
                    raise ValueError("Unpaired arrays")
                rows = [expand(c,s) for c,s in zip(codes,shares)]
                return ids,[list(col) for col in zip(*rows)],[]
            return pivot
    if profile!="weighted":
        return direct

    def weighted():
        ids,(sums,means),_ = direct()
        # The independent reference accepts null only for zero mass.
        means = [None if x is not None and math.isnan(x) else x for x in means]
        return ids,[sums,means],[]
    return weighted
