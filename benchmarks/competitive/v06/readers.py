"""Translate the measured reader settings and count decisions without pooling clocks."""
from collections import Counter, defaultdict
from functools import lru_cache

from evidence import must
import ledger
import method_index


@lru_cache(maxsize=1)
def guide():
    book=method_index.recipes()
    for key in ("exact-feature","exact-raster","gdal-feature","gdal-raster"):
        order=key.split("-")[1]
        book[key]["recipe"]=f"Python API with GDAL inputs and {order}-sequential traversal."
    book["terrio"]["recipe"]="Fractional zones with explicit band requests."
    book["terrio-reducer"]["recipe"]="Build ZonalReducer for the ordered zones and apply it to each raster."
    book["geohalo-npz"]["recipe"]="Build, serialize, reload and verify the sparse operator, then apply."
    book["cogzilla"]["recipe"]="Native request with exact intersections and planar mean from sum and count."
    for code,recipe in [
            ("columns","Multi-band request. Resolve column names by source band or request position."),
            ("per-band","Issue one request per band in order, preserving a single open reader."),
            ("blocks","Plan native block partitions, read each piece and combine selected bands.")]:
        book["cogzilla-"+code]=dict(project="Cogzilla",recipe=recipe)
    book["terra-grid"]=dict(project="terra",recipe="terra 1.9-50 with a planar grid on aligned coordinates.")
    for code in ("gdal-feature-rows","gdal-raster-rows","exactextractr","terra-grid"):
        book[code+"-cog"]=dict(book[code],recipe="Converted COG. "+book[code]["recipe"])
    return book


def project(code):
    return "Skarve" if ledger.mark(code)!="external" else guide()[code]["project"]


def roster(result):
    """Count actual reader configurations, independently of the number of contrasts per file."""
    data=defaultdict(list)
    for cell in result["primary"]["cells"]:
        if ledger.mark(cell["engine"])=="external":
            data[cell["engine"]].append(("registered",cell["eligible"]))
    for panel in result["panels"].values():
        for cell in panel["cells"]:
            if ledger.mark(cell["engine"])=="external":
                data[cell["engine"]].append((cell["panel"],cell["eligible"]))
    for code,items in sorted(data.items()):
        yield dict(rival=code,**guide()[code],panels=sorted({panel for panel,_ in items}),
                   settings=len(items),eligible=sum(ok for _,ok in items))


def decisions(rows):
    """Return one row per reader and fixed cost boundary. Keep formal and pointwise rules apart."""
    keys=("panel","scope","target","rival","clock","horizon")
    groups=defaultdict(list)
    for r in rows:
        if r["kind"]=="external":
            groups[tuple(r[k] for k in keys)].append(r)
    for k,items in groups.items():
        block=dict(zip(keys,k,strict=True))
        directions=Counter(r["pointwise_direction"] if r["scope"]=="pointwise" and r["n"]
                           else r["verdict"] for r in items)
        statuses={code:directions[code] for code in ("win","loss","equivalent","inconclusive","excluded")}
        must(sum(statuses.values())==len(items),"Reader count does not sum")
        yield dict(**block,project=project(block["rival"]),**statuses,slots=len(items),
                   eligible=sum(bool(r["n"]) for r in items),over_5=sum(r["loss_over_5"] for r in items))


def write(dest,result):
    from tables import grid
    settings=list(roster(result))
    pairs=[r for r in result["primary"]["decisions"]+result["comparisons"] if r["kind"]=="external"]
    groups=list(decisions(pairs))
    must(len(settings)==55 and {r["rival"] for r in settings}=={r["rival"] for r in groups},
         "Reader missing from inventory or unpriced")
    must(sum(r["slots"] for r in groups)==len(pairs) and
         sum(r["over_5"] for r in groups)==sum(r["loss_over_5"] for r in pairs),
         "Missing reader comparisons")
    fields=("panel","scope","project","rival","target","clock","horizon",
            "slots","eligible","win","loss","equivalent","inconclusive","excluded","over_5")
    (dest/"export/by-rival.csv").write_text(ledger.csv_text(groups,fields))
    (dest/"export/readers.csv").write_text(ledger.csv_text(settings,("project","rival","panels")))
    formal=[]
    for r in sorted(groups,key=lambda r:(r["panel"],r["rival"],r["target"])):
        if r["scope"]=="pointwise":
            continue
        formal.append([r[f] for f in ("panel","rival","target",*fields[7:])])
    lines=["# Which reader ran?",
           "[All decisions by reader and clock](export/by-rival.csv) · [Reader keys](export/readers.csv) · "
           "[Registered claims](REGISTERED.md) · [Setup included](SPECIALISTS.md) · "
           "[Detailed exclusions](ELIGIBILITY.md)",
           "## Formal comparisons by rival",
           "Wins and losses refer to Skarve. Each row uses the simultaneous bounds for its own "
           "family. The last column counts all paired medians where the rival was over 5% faster. "
           "It overlaps the verdict columns. The registered comparison uses the selected stage, "
           "with SKV conversion priced separately. Fixed and arrivals use the TIFF plan after "
           "four calls, including construction on both sides.",
           grid(["Panel","Rival","Target","Slots","Eligible","Wins","Losses","Equivalent",
                 "Uncertain","Excluded","Over 5%"],formal,text=(0,1,2)),
           "## All external settings",
           "Each key identifies one implementation and input method. Several settings can use the "
           "same project. This inventory includes custom computation methods, prebuilt files and "
           "diagnostic adapters. The counts here include every configuration in both registered stages "
           "where applicable. One configuration can supply multiple paired contrasts. The separate "
           "[long diagnostic](LONG.md) reuses the same operator keys.",
           "The [Python](../env/wheels/py.lock), [GDAL](../env/gdal-linux-64.lock), "
           "[R](../env/r-linux-64.lock) and [operator](../env/wheels/operators.lock) locks pin "
           "Terrio 0.15.0, exactextract 0.3.0, GDAL 3.13.4 for Python, exactextractr 0.10.1, "
           "GeoHalo 2.2.0 and extractrs 0.1.3. See the [archived sources](../env/sources.json), "
           "[Rust coverage versions](../coverage_trials/Cargo.toml), [second Rust build](../coverage_current/Cargo.toml), "
           "[cbr](../env/cbr.sh), [zonal](../env/zonal.sh), [Fiona](../env/wheels/fiona.lock) "
           "and [R worker](../worker.R) for the other builds and settings.",
           grid(["Project","Reader key","Eligible / attempted","Panels","Method"],
                [[r["project"],r["rival"],f'{r["eligible"]} / {r["settings"]}',", ".join(r["panels"]),r["recipe"]]
                 for r in settings],text=(0,1,3,4))]
    (dest/"ROSTER.md").write_text("\n\n".join(lines)+"\n")
    return dict(external_configurations=len(settings),reader_ledger_rows=len(groups))
