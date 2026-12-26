#!/usr/bin/env python3
"""Write what PROJ says about some coordinate systems, for the tests of the engine.

    python3 scripts/crs_checks.py [--tables src/crs] [--output src/crs/tests]

This needs pyproj, and takes a few seconds. The engine has its systems from the database of PROJ, by
`scripts/crs_tables.py`, but it does not use the program itself. So this is another opinion:

- `points.txt`: places in two systems, for each projection with each of its units, and for each kind of shift
- `notations.txt`: a system for each method, as files describe it if they do not say its number
"""

import argparse
import collections
import contextlib
import math
import os
import pathlib
import re
import warnings

os.environ["PROJ_NETWORK"] = "OFF"

import pyproj  # noqa: E402
from crs_tables import METHODS, header  # noqa: E402
from pyproj import CRS, Transformer  # noqa: E402

warnings.simplefilter("ignore")

# Where the engine is right on purpose, and PROJ is not. `src/crs/tests.rs` says why.
OTHERS = {31300, 6996, 6997}
# What a notation cannot say: grads and a turn of the map, and that a system on a sphere has another name.
UNSAID = {(4807, "PROJ"), (31300, "PROJ"), (102035, "WKT1_GDAL")}


def name_of(number):
    """The code of a system. Esri has few numbers below those that EPSG can have."""
    for authority in ("EPSG", "ESRI"):
        try:
            return CRS.from_authority(authority, number)
        except pyproj.exceptions.CRSError:
            pass
    raise ValueError(number)


def some(rows, most):
    """A few of many, as far apart as they can be."""
    return rows if len(rows) <= most else [rows[round(i * (len(rows) - 1) / (most - 1))] for i in range(most)]


def lines_of(path):
    return [line.rstrip("\n") for line in path.open() if not line.startswith("#")]


def places(crs):
    """Longitudes and latitudes in the area of a system."""
    area = crs.area_of_use
    west, south, east, north = area.bounds if area else (-180, -90, 180, 90)
    east += 360 * (east < west)
    # On maps of the whole Earth, the second one is Boston, which satellites can see.
    for a, b in ((0.21, 0.34), (0.3, 0.73), (0.88, 0.79)):
        longitude = (west + (east - west) * a + 180) % 360 - 180
        yield longitude, south + (north - south) * b


def moved(source, target, x, y):
    """A place in another system, if PROJ finds the way there and back, and does not guess it."""
    try:
        way = Transformer.from_crs(source, target, always_xy=True)
    except pyproj.exceptions.ProjError:
        return []
    there = way.transform(x, y)
    # Fails if there is only one way.
    with contextlib.suppress(pyproj.exceptions.ProjError):
        way = way.get_last_used_operation()
    # PROJ does not know the way back for some maps.
    back = way.transform(*there, direction="INVERSE") if way.has_inverse else (x, y)
    is_found = all(map(math.isfinite, (*there, *back))) and math.dist(back, (x, y)) < 1e-9
    if not is_found or "Ballpark" in way.description:
        return []
    # Micrometres.
    digits = 11 if target.is_geographic else 6
    return [f"{x} {y} {round(there[0], digits)} {round(there[1], digits)}"]


def maps(tables):
    groups = collections.defaultdict(list)
    for line in lines_of(tables / "projected.txt"):
        code, base, *rest = line.split(" ")
        if int(code) not in OTHERS and not base.startswith("="):
            # The projection, the unit, and where its axes point.
            words = tuple(word for word in rest if not re.fullmatch(r"-?[0-9.]+", word))
            groups[words].append((int(code), base))
    for _, rows in sorted(groups.items()):
        for number, base in some(rows, 4):
            crs = name_of(number)
            for place in places(crs):
                found = moved(crs.geodetic_crs, crs, *on_axes_of(crs, *place))
                yield from (f"{base} {number} {line}" for line in found)


def on_axes_of(crs, longitude, latitude):
    """A place in degrees from Greenwich, in the unit of a system and from its own prime meridian."""
    meridian = crs.prime_meridian.longitude * math.degrees(crs.prime_meridian.unit_conversion_factor)
    unit = math.degrees(crs.geodetic_crs.axis_info[0].unit_conversion_factor)
    return [round(degrees / unit, 3) for degrees in (longitude - meridian, latitude)]


def shifts(tables):
    groups = collections.defaultdict(list)
    lines = lines_of(tables / "shifts.txt")
    starts = [i for i, line in enumerate(lines) if ">" in line] + [len(lines)]
    for start, end in zip(starts, starts[1:]):
        source, target = (int(part.split()[0]) for part in lines[start].split(">"))
        for line in some(lines[start + 1:end], 2):
            box, _, numbers = line.rpartition(" | ")
            groups[len(numbers.split()), bool(box)].append((source, target, box))
    for _, rows in sorted(groups.items()):
        for source, target, box in some(rows, 16):
            crs = name_of(source)
            if box:
                west, south, east, north = map(float, box.split())
                place = (west + east) / 2, (south + north) / 2
            else:
                place = list(places(crs))[1]
            found = moved(crs, name_of(target), *on_axes_of(crs, *place))
            yield from (f"{source} {target} {line}" for line in found)


def notations(tables):
    systems = {}
    lines = lines_of(tables / "projected.txt")
    for line in sorted(lines, key=lambda line: " =" in line):
        crs = name_of(int(line.split(" ")[0]))
        if not crs.is_compound:
            systems.setdefault(crs.coordinate_operation.method_name, crs)
    assert set(systems) >= set(METHODS), set(METHODS) - set(systems)
    # Another meridian and grads, feet, axes to the south and west, and those without a map.
    more = [name_of(number) for number in (27572, 2263, 2053, 5513, 4326, 4807, 4979, 7405)]
    for crs in (*systems.values(), *more):
        number = crs.to_authority()[1]
        for kind in ("PROJ", "WKT1_GDAL", "WKT1_ESRI", "WKT2_2019"):
            if (int(number), kind) in UNSAID:
                continue
            try:
                text = crs.to_proj4() if kind == "PROJ" else crs.to_wkt(kind)
            except pyproj.exceptions.CRSError:
                continue
            if text:
                yield f"{number} {kind} {bare(text)}"


def bare(text):
    """A definition without numbers of systems, and without what is only for people."""
    text = re.sub(r"\s*\n\s*", "", text)
    text = re.sub(r',\s*(ID|AUTHORITY)\["[^"]*",("[^"]*"|\d+)\]', "", text)
    return re.sub(r',\s*USAGE\[SCOPE\["[^"]*"\],AREA\["[^"]*"\],BBOX\[[^\]]*\]\]', "", text)


def main():
    root = pathlib.Path(__file__).parents[1] / "src" / "crs"
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--tables", type=pathlib.Path, default=root)
    parser.add_argument("--output", type=pathlib.Path, default=root / "tests")
    options = parser.parse_args()
    options.output.mkdir(exist_ok=True)
    found = [*maps(options.tables), *shifts(options.tables)]
    text = "Two systems, a place in the first one, and the same in the second one. Eastings and longitudes come first."
    (options.output / "points.txt").write_text(header(text, "crs_checks.py") + "\n".join(found) + "\n")
    found = notations(options.tables)
    text = "A system, a notation, and how the system is written in it, without its number."
    (options.output / "notations.txt").write_text(header(text, "crs_checks.py") + "\n".join(found) + "\n")


if __name__ == "__main__":
    main()
