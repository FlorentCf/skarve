#!/usr/bin/env python3
"""Write the tables of coordinate systems that the engine reads, from the database of PROJ.

    python3 scripts/crs_tables.py [--output src/crs] [--work FOLDER]

This needs pyproj, and takes a few minutes. PROJ has its definitions from the EPSG dataset and from Esri. The tables
hold what the engine needs to move points from one system to another by itself:

- `projected.txt`: systems in metres, feet and so on, with their projection and its parameters
- `geographic.txt`: systems in degrees, with their ellipsoid, and what files call them
- `shifts.txt`: how far the same longitude and latitude in two systems are apart, and where this is known

What PROJ only knows with grids is left out, and so are the few projections that PROJ does not know either.
"""

import argparse
import collections
import functools
import itertools
import json
import math
import multiprocessing
import os
import pathlib
import re
import sqlite3
import sys
import warnings

# The tables must not depend on the computer that they are made on.
os.environ["PROJ_NETWORK"] = "OFF"

import pyproj  # noqa: E402
from pyproj import CRS, Transformer  # noqa: E402
from pyproj.database import query_crs_info  # noqa: E402
from pyproj.transformer import TransformerGroup  # noqa: E402

warnings.simplefilter("ignore")

KINDS = ("GEOGRAPHIC_2D_CRS", "GEOGRAPHIC_3D_CRS", "PROJECTED_CRS", "COMPOUND_CRS")
BOX = ("west_longitude", "south_latitude", "east_longitude", "north_latitude")
FOOT, SURVEY_FOOT = 0.3048, 1200 / 3937
GRS_1980 = {"semi_major_axis": 6378137, "inverse_flattening": 298.257222101}

# What the parameters are called here. The names are those of PROJ.
PARAMETERS = {
    "Latitude of natural origin": "lat_0",
    "Longitude of natural origin": "lon_0",
    "Scale factor at natural origin": "k",
    "False easting": "x_0",
    "False northing": "y_0",
    "Latitude of false origin": "lat_0",
    "Longitude of false origin": "lon_0",
    "Easting at false origin": "x_0",
    "Northing at false origin": "y_0",
    "Latitude of projection centre": "lat_0",
    "Longitude of projection centre": "lon_0",
    "Easting at projection centre": "x_0",
    "Northing at projection centre": "y_0",
    "Scale factor at projection centre": "k",
    "Azimuth at projection centre": "alpha",
    "Angle from Rectified to Skew Grid": "gamma",
    "Latitude of 1st standard parallel": "lat_1",
    "Latitude of 2nd standard parallel": "lat_2",
    "Latitude of standard parallel": "lat_ts",
    "Longitude of origin": "lon_0",
    "Co-latitude of cone axis": "alpha",
    "Latitude of pseudo standard parallel": "lat_1",
    "Scale factor on pseudo standard parallel": "k",
    "Ellipsoid scaling factor": "k",
    "Projection plane origin height": "h",
    "Latitude of 1st point": "lat_1",
    "Longitude of 1st point": "lon_1",
    "Latitude of 2nd point": "lat_2",
    "Longitude of 2nd point": "lon_2",
    "Latitude of topocentric origin": "lat_0",
    "Longitude of topocentric origin": "lon_0",
    "Viewpoint height": "h",
    "Satellite Height": "h",
    "False_Easting": "x_0",
    "False_Northing": "y_0",
    "Central_Meridian": "lon_0",
}
OFFSETS = ("x_0", "y_0")

# The projections with their parameters, in the order of the table. `src/crs/maps.rs` has the same list.
MAPS = {
    "aea": "lat_0 lon_0 lat_1 lat_2 x_0 y_0",
    "aeqd": "lat_0 lon_0 x_0 y_0",
    "aitoff": "lon_0 x_0 y_0",
    "bonne": "lat_1 lon_0 x_0 y_0",
    "cass": "lat_0 lon_0 x_0 y_0",
    "cass_hyperbolic": "lat_0 lon_0 x_0 y_0",
    "cea": "lat_ts lon_0 x_0 y_0",
    "cea_sphere": "lat_ts lon_0 x_0 y_0",
    "col_urban": "lat_0 lon_0 h x_0 y_0",
    "comill": "lon_0 x_0 y_0",
    "crast": "lon_0 x_0 y_0",
    "eck1": "lon_0 x_0 y_0",
    "eck2": "lon_0 x_0 y_0",
    "eck3": "lon_0 x_0 y_0",
    "eck4": "lon_0 x_0 y_0",
    "eck5": "lon_0 x_0 y_0",
    "eck6": "lon_0 x_0 y_0",
    "eqc": "lat_ts lat_0 lon_0 x_0 y_0",
    "eqdc": "lat_0 lon_0 lat_1 lat_2 x_0 y_0",
    "eqearth": "lon_0 x_0 y_0",
    "gall": "lon_0 x_0 y_0",
    "geos": "lon_0 h x_0 y_0",
    "gnom": "lat_0 lon_0 x_0 y_0",
    "guam": "lat_0 lon_0 x_0 y_0",
    "hammer": "lon_0 x_0 y_0",
    "igh": "lon_0 x_0 y_0",
    "igh_o": "lon_0 x_0 y_0",
    "krovak": "lat_0 lon_0 alpha lat_1 k x_0 y_0",
    "labrd": "lat_0 lon_0 alpha k x_0 y_0",
    "laea": "lat_0 lon_0 x_0 y_0",
    "laea_sphere": "lat_0 lon_0 x_0 y_0",
    "lcc": "lat_0 lon_0 lat_1 lat_2 k x_0 y_0",
    "loxim": "lat_1 lon_0 x_0 y_0",
    "mbtfpq": "lon_0 x_0 y_0",
    "merc": "lat_ts lon_0 k x_0 y_0",
    "mill": "lon_0 x_0 y_0",
    "mod_krovak": "lat_0 lon_0 alpha lat_1 k x_0 y_0",
    "moll": "lon_0 x_0 y_0",
    "natearth": "lon_0 x_0 y_0",
    "natearth2": "lon_0 x_0 y_0",
    "nsper": "lat_0 lon_0 h x_0 y_0",
    "nzmg": "lat_0 lon_0 x_0 y_0",
    "omerc": "lat_0 lon_0 alpha gamma k x_0 y_0",
    "omerc_origin": "lat_0 lon_0 alpha gamma k x_0 y_0",
    "omerc_points": "lat_0 lat_1 lon_1 lat_2 lon_2 k x_0 y_0",
    "ortho": "lat_0 lon_0 alpha k x_0 y_0",
    "ortho_sphere": "lat_0 lon_0 x_0 y_0",
    "patterson": "lon_0 x_0 y_0",
    "poly": "lat_0 lon_0 x_0 y_0",
    "qua_aut": "lon_0 x_0 y_0",
    "robin": "lon_0 x_0 y_0",
    "sinu": "lon_0 x_0 y_0",
    "somerc": "lat_0 lon_0 k x_0 y_0",
    "stere": "lat_0 lon_0 lat_ts k x_0 y_0",
    "sterea": "lat_0 lon_0 k x_0 y_0",
    "times": "lon_0 x_0 y_0",
    "tmerc": "lat_0 lon_0 k x_0 y_0",
    "tpeqd": "lat_1 lon_1 lat_2 lon_2 x_0 y_0",
    "vandg": "lon_0 x_0 y_0",
    "wag4": "lon_0 x_0 y_0",
    "wag5": "lon_0 x_0 y_0",
    "wag7": "lon_0 x_0 y_0",
    "webmerc": "lon_0 x_0 y_0",
    "wink1": "lat_ts lon_0 x_0 y_0",
    "wink2": "lat_1 lon_0 x_0 y_0",
    "wintri": "lat_1 lon_0 x_0 y_0",
}

# The methods of EPSG and Esri whose parameters only need other names. Not the "Hotine Oblique Mercator Two Point Natural
# Origin" of Esri: PROJ has it, but not for the points of the only two systems, so that nobody can check their origin.
METHODS = {
    "Transverse Mercator": "tmerc",
    "Transverse Mercator 3D": "tmerc",
    "Transverse Mercator (South Orientated)": "tmerc",
    "Lambert Conic Conformal (1SP)": "lcc",
    "Lambert Conic Conformal (2SP)": "lcc",
    "Lambert Conic Conformal (2SP Belgium)": "lcc",
    "Lambert Conic Conformal (2SP Michigan)": "lcc",
    "Lambert Conic Conformal (1SP variant B)": "lcc",
    "Lambert Conic Conformal (West Orientated)": "lcc",
    "Hotine Oblique Mercator (variant A)": "omerc_origin",
    "Hotine Oblique Mercator (variant B)": "omerc",
    "Laborde Oblique Mercator": "labrd",
    "Albers Equal Area": "aea",
    "Lambert Azimuthal Equal Area": "laea",
    "Lambert Azimuthal Equal Area (Spherical)": "laea_sphere",
    "Cassini-Soldner": "cass",
    "Hyperbolic Cassini-Soldner": "cass_hyperbolic",
    "Polar Stereographic (variant A)": "stere",
    "Polar Stereographic (variant B)": "stere",
    "Polar Stereographic (variant C)": "stere",
    "Stereographic": "stere",
    "Oblique Stereographic": "sterea",
    "Mercator (variant A)": "merc",
    "Mercator (variant B)": "merc",
    "Mercator (1SP) (Spherical)": "merc",
    "Popular Visualisation Pseudo Mercator": "webmerc",
    "Equidistant Cylindrical": "eqc",
    "Equidistant Cylindrical (Spherical)": "eqc",
    "Azimuthal Equidistant": "aeqd",
    "Modified Azimuthal Equidistant": "aeqd",
    "Guam Projection": "guam",
    "American Polyconic": "poly",
    "Equidistant Conic": "eqdc",
    "Krovak": "krovak",
    "Krovak (North Orientated)": "krovak",
    "Krovak Modified": "mod_krovak",
    "Krovak Modified (North Orientated)": "mod_krovak",
    "Lambert Cylindrical Equal Area": "cea",
    "Lambert Cylindrical Equal Area (Spherical)": "cea_sphere",
    "Bonne": "bonne",
    "Bonne (South Orientated)": "bonne",
    "Colombia Urban": "col_urban",
    "Local Orthographic": "ortho",
    "Orthographic (Spherical)": "ortho_sphere",
    "New Zealand Map Grid": "nzmg",
    "Equal Earth": "eqearth",
    "Sinusoidal": "sinu",
    "Miller Cylindrical": "mill",
    "Mollweide": "moll",
    "Robinson": "robin",
    "Eckert I": "eck1",
    "Eckert II": "eck2",
    "Eckert III": "eck3",
    "Eckert IV": "eck4",
    "Eckert V": "eck5",
    "Eckert VI": "eck6",
    "Gall Stereographic": "gall",
    "Winkel I": "wink1",
    "Winkel II": "wink2",
    "Winkel Tripel": "wintri",
    "Quartic Authalic": "qua_aut",
    "Loximuthal": "loxim",
    "Van Der Grinten": "vandg",
    "Two Point Equidistant": "tpeqd",
    "Aitoff": "aitoff",
    "Hammer_Aitoff": "hammer",
    "Flat Polar Quartic": "mbtfpq",
    "Craster Parabolic": "crast",
    "Times": "times",
    "Vertical Perspective": "nsper",
    "Wagner IV": "wag4",
    "Wagner V": "wag5",
    "Wagner VII": "wag7",
    "Natural Earth": "natearth",
    "Natural Earth II": "natearth2",
    "Patterson": "patterson",
    "Compact Miller": "comill",
    "Gnomonic": "gnom",
    "Geostationary Satellite (Sweep Y)": "geos",
    "Interrupted Goode Homolosine": "igh",
    "Interrupted Goode Homolosine Ocean": "igh_o",
}


def number(value, digits=15):
    """The shortest text for a number."""
    text = format(float(value), f".{digits}g")
    if "e" in text:
        text = format(float(text), ".20f").rstrip("0").rstrip(".")
    return "0" if text in ("-0", "") else text


def size(unit):
    """How many metres or degrees a unit has."""
    if isinstance(unit, str):
        return 1.0
    known = {"foot": FOOT, "US survey foot": SURVEY_FOOT, "grad": 0.9, "Degree": 1.0}
    factor = unit["conversion_factor"]
    if unit["type"] == "AngularUnit":
        # Written as degrees, minutes and seconds, it still is a degree.
        factor = 1.0 if abs(math.degrees(factor) - 1) < 1e-9 else math.degrees(factor)
    return known.get(unit["name"], factor)


def quantity(value):
    """A length in metres or an angle in degrees, as PROJJSON writes it."""
    return value["value"] * size(value["unit"]) if isinstance(value, dict) else value


# ---- Systems in metres ----


def projection(crs):
    """The projection, the values of its parameters, the size of the unit in metres, and where x and y point."""
    method = crs["conversion"]["method"]["name"]
    name = METHODS.get(method)
    axes = crs["coordinate_system"]["axis"]
    unit = size(axes[0]["unit"])
    if name is None or unit != size(axes[1]["unit"]):
        return None
    given = {}
    for parameter in crs["conversion"].get("parameters", []):
        key = PARAMETERS.get(parameter["name"])
        if key is None:
            return None
        value = quantity(parameter)
        if key == "k" and abs(parameter["value"] - 1) < 0.1:
            # Two old systems have this in parts per million by mistake.
            value = parameter["value"]
        if key in OFFSETS:
            # In the unit of the system itself, which mostly is what was written.
            same = size(parameter["unit"]) == unit
            value = parameter["value"] if same else float(number(quantity(parameter) / unit, 13))
        given[key] = value
    directions = [axis["direction"] for axis in axes[:2]]
    points = "".join(direction[0] for direction in directions)
    if set(directions) <= {"north", "south"} or points in ("en", "ne"):
        # On a map around a pole, both axes point to the north or to the south.
        points = "en"
    elif points == "nw":
        points = "wn"
    if method == "Lambert Conic Conformal (1SP)" or "West Orientated" in method:
        given["lat_1"] = given["lat_2"] = given["lat_0"]
    elif method == "Lambert Conic Conformal (1SP variant B)":
        given["lat_1"] = given["lat_2"] = [
            p["value"] for p in crs["conversion"]["parameters"] if p["name"] == "Latitude of natural origin"
        ][0]
        given["lat_0"] = [p["value"] for p in crs["conversion"]["parameters"] if "false origin" in p["name"]][0]
    elif method == "Lambert Conic Conformal (2SP Belgium)":
        # This one is turned by 29.2985 seconds around the centre of its parallels.
        given["lon_0"] += 29.2985 / 3600 / cone(crs, given)
    elif method == "Hotine Oblique Mercator (variant B)" and given["alpha"] == given["gamma"] == 90:
        name = "somerc"
        del given["alpha"], given["gamma"]
    elif name.endswith("_sphere") and len(set(axes_of(datum_of(crs["base_crs"])["ellipsoid"]))) == 1:
        name = name.removesuffix("_sphere")
    elif method.startswith("Krovak") and method.endswith("(North Orientated)"):
        given["x_0"], given["y_0"] = -given["x_0"], -given["y_0"]
    elif name == "stere" and "lat_ts" in given:
        given["lat_0"] = math.copysign(90, given["lat_ts"])
        if method.endswith("(variant C)"):
            # Its offsets are where the meridian of the origin meets the parallel that is true to scale.
            a, b = axes_of(datum_of(crs["base_crs"])["ellipsoid"])
            sine = math.sin(math.radians(given["lat_ts"]))
            radius = a * math.sqrt((1 - sine**2) / (1 - (1 - (b / a) ** 2) * sine**2))
            given["y_0"] = round(given["y_0"] + math.copysign(radius / unit, given["lat_ts"]), 6)
    wanted = MAPS[name].split()
    for key, other in (("lat_ts", "lat_1"), ("lat_1", "lat_0")):
        # The only parallel of a map has several names.
        if key in wanted and key not in given and other in given and other not in wanted:
            given[key] = given.pop(other)
    defaults = {"k": 1, "lat_0": 0, "lat_ts": 0, "alpha": 0}
    if name == "stere" and "lat_ts" not in given:
        given["lat_ts"] = math.copysign(90, given["lat_0"])
    values = [given.pop(key) if key in given else defaults[key] for key in wanted]
    # A cylinder has no origin in the north or south. One old definition gives one anyway.
    if given.pop("lat_0", 0) or given:
        return None
    return name, values, unit, points


def cone(crs, given):
    """How much of a full turn a cone with two standard parallels covers when it lies flat."""
    a, b = axes_of(datum_of(crs["base_crs"])["ellipsoid"])
    e = math.sqrt(1 - (b / a) ** 2)

    def parts(latitude):
        sine = math.sin(math.radians(latitude))
        wide = math.cos(math.radians(latitude)) / math.sqrt(1 - (e * sine) ** 2)
        narrow = math.tan(math.pi / 4 - math.radians(latitude) / 2) * ((1 + e * sine) / (1 - e * sine)) ** (e / 2)
        return math.log(wide), math.log(narrow)

    (one, two), (three, four) = parts(given["lat_1"]), parts(given["lat_2"])
    return (one - three) / (two - four)


# ---- Systems in degrees ----


def axes_of(ellipsoid):
    """Both half axes in metres."""
    if "radius" in ellipsoid:
        return (quantity(ellipsoid["radius"]),) * 2
    a = quantity(ellipsoid["semi_major_axis"])
    if "semi_minor_axis" in ellipsoid:
        return a, quantity(ellipsoid["semi_minor_axis"])
    return a, a - a / ellipsoid["inverse_flattening"]


def shape(ellipsoid):
    """The longer half axis, and the shorter one or the inverse flattening, whichever defines it."""
    a, b = axes_of(ellipsoid)
    second = ellipsoid.get("inverse_flattening") or (0 if a == b else b)
    return number(a), number(second)


def plain(name):
    """A name without what is written differently by every program. `src/crs/tables.rs` does the same."""
    name = re.sub("^(gcs|d)_", "", name.lower())
    return re.sub("[^a-z0-9+]", "", name)


def datum_of(crs):
    return crs.get("datum") or crs["datum_ensemble"]


def identity(crs):
    """What makes two systems in degrees the same but for the order of their axes, their heights and their unit."""
    datum = datum_of(crs)
    meridian = quantity(datum.get("prime_meridian", {}).get("longitude", 0))
    return plain(datum["name"]), shape(datum["ellipsoid"]), number(meridian)


def unit_of(crs):
    return size(crs["coordinate_system"]["axis"][0]["unit"])


# ---- Shifts ----

Shift = collections.namedtuple("Shift", "turn moved offset axes is_exact")
"""Longitudes and latitudes are moved by `offset` degrees, and are on an ellipsoid with these half axes from then on.
Then a place at p metres from the middle of the Earth, with three coordinates, gets to turn * p + moved."""
SECOND = math.radians(1 / 3600)
ELLIPSOIDS = pyproj.list.get_ellps_map()
MERIDIANS = pyproj.list.get_prime_meridians_map()


def times(one, two):
    return [[sum(a * b for a, b in zip(row, column)) for column in zip(*two)] for row in one]


def apply(turn, point):
    return [sum(a * b for a, b in zip(row, point)) for row in turn]


def helmert(step):
    """The shift of a step with up to seven parameters, as PROJ does it."""
    rx, ry, rz = (float(step.get(key, 0)) * SECOND for key in ("rx", "ry", "rz"))
    if step.get("convention") == "coordinate_frame":
        rx, ry, rz = -rx, -ry, -rz
    if "exact" in step:
        about_x = [[1, 0, 0], [0, math.cos(rx), -math.sin(rx)], [0, math.sin(rx), math.cos(rx)]]
        about_y = [[math.cos(ry), 0, math.sin(ry)], [0, 1, 0], [-math.sin(ry), 0, math.cos(ry)]]
        about_z = [[math.cos(rz), -math.sin(rz), 0], [math.sin(rz), math.cos(rz), 0], [0, 0, 1]]
        # The order in which the coordinates of both conventions are turned.
        first, last = (about_z, about_x) if step["convention"] == "position_vector" else (about_x, about_z)
        turn = times(last, times(about_y, first))
    else:
        turn = [[1, -rz, ry], [rz, 1, -rx], [-ry, rx, 1]]
    scale = 1 + float(step.get("s", 0)) * 1e-6
    turn = [[scale * value for value in row] for row in turn]
    moved = [float(step.get(key, 0)) for key in ("x", "y", "z")]
    if step["proj"] == "molobadekas":
        pivot = [float(step.get(key, 0)) for key in ("px", "py", "pz")]
        moved = [t + p - q for t, p, q in zip(moved, pivot, apply(turn, pivot))]
    if "inv" in step:
        # The other way, PROJ takes the turned rows for the columns, which is almost the inverse.
        turn = [[value / scale**2 for value in column] for column in zip(*turn)]
        moved = [-value for value in apply(turn, moved)]
    return turn, moved


def degrees(meridian):
    """A prime meridian of PROJ in degrees."""
    text = MERIDIANS.get(meridian, meridian)
    found = re.fullmatch(r"(\d+)d(?:(\d+)')?(?:([\d.]+)\")?([EW])", text)
    if not found:
        return float(text)
    parts = [float(part or 0) for part in found.groups()[:3]]
    return (parts[0] + parts[1] / 60 + parts[2] / 3600) * (-1 if found[4] == "W" else 1)


def ellipsoid_of(step):
    """Both half axes of the ellipsoid of a step in metres."""
    known = dict(ELLIPSOIDS[step["ellps"]], ellps=1) if "ellps" in step else step
    if "R" in known:
        return (float(known["R"]),) * 2
    a = float(known["a"])
    return a, float(known["b"]) if "b" in known else a - a / float(known["rf"])


def meridian_of(crs):
    return quantity(datum_of(crs).get("prime_meridian", {}).get("longitude", 0))


def shift_of(pipeline, source, target):
    """What the steps of PROJ do to longitudes and latitudes, but for their unit and prime meridian."""
    turn, moved, offset = [[1, 0, 0], [0, 1, 0], [0, 0, 1]], [0, 0, 0], [0, 0]
    axes, onward, is_exact, meridians, last = None, None, False, [], 0
    steps = []
    for word in pipeline.split():
        if word == "step" or not steps:
            steps.append({})
        key, _, value = word.partition("=")
        steps[-1][key] = value
    for step in steps:
        kind = step.get("proj")
        if kind in ("helmert", "molobadekas"):
            next_turn, next_moved = helmert(step)
            turn, moved = times(next_turn, turn), [a + b for a, b in zip(apply(next_turn, moved), next_moved)]
            is_exact = is_exact or "exact" in step
        elif kind == "geogoffset" and axes is None and "inv" not in step:
            offset = [value + float(step.get(key, 0)) / 3600 for value, key in zip(offset, ("dlon", "dlat"))]
        elif kind == "longlat":
            # Some ways turn the prime meridian by a bit more than it is away from Greenwich.
            meridian = degrees(step.get("pm", "0"))
            if "inv" in step and axes is None:
                meridians.append(meridian)
            elif "inv" in step or abs(meridian - meridian_of(target)) > 1e-7:
                raise ValueError(f"an unknown step: {step}")
            else:
                last = meridian
        elif kind == "cart":
            if "inv" in step:
                onward = ellipsoid_of(step)
            else:
                axes = axes or ellipsoid_of(step)
        elif kind not in ("pipeline", "unitconvert", "axisswap", "push", "pop", "noop"):
            raise ValueError(f"an unknown step: {step}")
    # Others leave out that of the target, and mean longitudes from there.
    offset[0] += sum(meridians) - meridian_of(source) + meridian_of(target) - last
    offset = [value if abs(value) > 1e-7 else 0 for value in offset]
    is_moved = moved != [0, 0, 0]
    if is_moved and not are_near(onward, axes_of(datum_of(target)["ellipsoid"])):
        raise ValueError(f"the way ends on another ellipsoid: {pipeline}")
    if not is_moved and any(offset):
        axes = axes_of(datum_of(target)["ellipsoid"])
    if axes and are_near(axes, axes_of(datum_of(source)["ellipsoid"])):
        axes = None
    return Shift(turn, moved, offset, axes, is_exact)


def are_near(one, other):
    """Whether two ellipsoids are the same but for a millimetre. Those of GRS 1980 and WGS 84 are."""
    return all(abs(a - b) < 1e-3 for a, b in zip(one, other))


def is_nothing(shift):
    is_turned = any(abs(shift.turn[i][j] - (i == j)) > 1e-15 for i in range(3) for j in range(3))
    return not (is_turned or any(shift.moved) or any(shift.offset))


def centre(box, ellipsoid):
    """The place in the middle of a box, in metres from the middle of the Earth."""
    longitude, latitude = map(math.radians, middle(box))
    a, b = axes_of(ellipsoid)
    curve = a / math.sqrt(1 - (1 - (b / a) ** 2) * math.sin(latitude) ** 2)
    level = curve * math.cos(latitude)
    return level * math.cos(longitude), level * math.sin(longitude), curve * (b / a) ** 2 * math.sin(latitude)


def parameters(shift, middle):
    """The three or seven parameters of a shift, the offset in degrees if there is one, and the ellipsoid after it if
    that is another one. Or three rows of a matrix and three metres, if the turns are large."""
    turn = shift.turn
    if shift.is_exact:
        assert not any(shift.offset) and shift.axes is None
        return " ".join(number(value) for value in [*itertools.chain(*turn), *shift.moved])
    scale = sum(turn[i][i] for i in range(3)) / 3
    turns = [(turn[i][j] - turn[j][i]) / 2 / scale for i, j in ((2, 1), (0, 2), (1, 0))]
    rx, ry, rz = turns
    simple = [[scale, -scale * rz, scale * ry], [scale * rz, scale, -scale * rx], [-scale * ry, scale * rx, scale]]
    # Several turns are not exactly one of this kind, so that it is right in the middle of the area.
    rest = [a - b for a, b in zip(apply(turn, middle), apply(simple, middle))]
    values = [number(round(value + more, 4)) for value, more in zip(shift.moved, rest)]
    others = [number(round(value / SECOND, 6)) for value in turns] + [number(round((scale - 1) * 1e6, 6))]
    offset = [number(round(value, 12)) for value in shift.offset]
    if any(value != "0" for value in others + offset) or shift.axes:
        values += others
    if any(value != "0" for value in offset) or shift.axes:
        values += offset
    if shift.axes:
        a, b = shift.axes
        values += [number(a), "298.257222101" if are_near((a, b), axes_of(GRS_1980)) else number(b)]
    return " ".join(values)


# EPSG has the turns for Kosovo (9142, 9143) in arc-seconds as a position vector, and that is 1.6 km away from where the
# ways for Serbia and North Macedonia lead. In centesimal seconds as a coordinate frame, it is 1 m.
KOSOVO = (
    "rx=-13.79189 ry=-0.81467 rz=41.21533 s=-17.40368 convention=position_vector",
    "rx=-4.46857236 ry=-0.26395308 rz=13.35376692 s=-17.40368 convention=coordinate_frame",
)
WRONG = (
    # EPSG:1812 is 190 m away from three others all over Thailand, and one of those is from 62 stations. As a coordinate
    # frame instead of a position vector it would be near them.
    "Indian 1975 to WGS 84 (4)",
    # GGRS87 is another one on that island, but the second step is the one for the rest of Greece: 315 m.
    "HTRS07_To_GGRS87_Kastellorizo + GGRS87 to WGS 84 (1)",
)


def trusted(found, source, target):
    """The ways that can be right, out of those that PROJ knows."""
    known = [(*way[:4], way[4].replace(*KOSOVO)) for way in found if not is_made_up(way)]
    known = [way for way in known if not any(name in way[3] for name in WRONG)]
    ellipsoid = datum_of(source)["ellipsoid"]
    shifts = [shift_of(way[4], source, target) for way in known]
    if any(map(is_nothing, shifts)):
        # Systems that are the same somewhere were both made with satellites. Longer ways lead through one that was not.
        return [way for way, shift in zip(known, shifts) if length(shift, centre(way[1], ellipsoid)) < 5]
    return known


def length(shift, place):
    """About how many metres a shift moves a place."""
    moved = [a + b for a, b in zip(apply(shift.turn, place), shift.moved)]
    return math.dist(place, moved) + math.radians(math.hypot(*shift.offset)) * math.hypot(*place)


def ways(job):
    """The ways from one system to another that PROJ knows without grids, given a place in the area of both."""
    one, two, place = job
    try:
        found = [facts(way) for way in TransformerGroup(one, two, always_xy=True).transformers]
        if all(map(is_made_up, found)):
            # Some ways are only in the list after PROJ has looked for them once more.
            way = Transformer.from_crs(one, two, always_xy=True)
            way.transform(*place)
            found = [facts(way.get_last_used_operation())]
    except pyproj.exceptions.ProjError:
        found = []
    return (one, two), found


def facts(way):
    area = way.area_of_use
    box = area.bounds if area else (-180, -90, 180, 90)
    return way.accuracy, box, area.name if area else "", way.description, way.definition


def best_ways(group):
    """The ways to WGS 84 from the first system of a group that has any."""
    first = None
    for name, place in group:
        found = ways((name, "EPSG:4326", place))
        if not all(map(is_made_up, found[1])):
            return found
        first = first or found
    return first


def is_in(box, longitude, latitude):
    west, south, east, north = box
    level = west <= longitude <= east if west <= east else longitude >= west or longitude <= east
    return level and south <= latitude <= north


def chosen(found, inside):
    """The way that PROJ takes, out of those whose area has the place in it."""
    best = None
    for at in inside:
        accuracy, box, area, name, _ = found[at]
        if best is None:
            best = at
            continue
        now = found[best]
        is_known = area not in ("", "unknown")
        is_smaller = extent(box) < extent(now[1]) and (is_known or now[2] in ("", "unknown"))
        if (0 <= accuracy < now[0] or accuracy == now[0] and is_smaller) and "- offshore" not in area:
            best = at
    return best


def extent(box):
    west, south, east, north = box
    width = east - west + (360 if west > east else 0)
    return width * (math.sin(math.radians(north)) - math.sin(math.radians(south)))


def in_order(found):
    """Boxes and their ways in such an order that PROJ takes the first of them that has the place in it."""
    pieces = []
    for low, high, most in ((0, 2, 180), (1, 3, 90)):
        edges = sorted({-most, most, *(way[1][at] for way in found for at in (low, high))})
        pieces.append(list(zip(edges, edges[1:])))
    after = {at: set() for at in range(len(found))}
    winners = {}
    for (south, north), (west, east) in itertools.product(pieces[1], pieces[0]):
        middle = (west + east) / 2, (south + north) / 2
        inside = [at for at, way in enumerate(found) if is_in(way[1], *middle)]
        if inside:
            best = winners[west, south, east, north] = chosen(found, inside)
            after[best].update(set(inside) - {best})
    order, left = [], sorted(set(winners.values()))
    while left:
        # If each of some comes before another one of them somewhere, begin with the one where that matters least.
        wins = {at: sum(at in after[other] for other in left if other != at) for at in left}
        order.append(min(left, key=wins.get))
        left.remove(order[-1])
    # And make up for that with small boxes in front of all others.
    more = []
    for (west, south, east, north), best in winners.items():
        middle = (west + east) / 2, (south + north) / 2
        if next(at for at in order if is_in(found[at][1], *middle)) != best:
            if more and more[-1][1] == best and more[-1][0][1:] == (south, west, north):
                west = more.pop()[0][0]
            more.append(((west, south, east, north), best))
    return more + [(found[at][1], at) for at in order]


def is_made_up(way):
    """Whether PROJ does not know a way, and says that both systems are the same."""
    return "allpark" in way[3] or way[0] == 0 and re.search("Transformation from|Null geographic offset", way[3])


def is_around(way):
    """Whether a way goes through WGS 84."""
    return sum("WGS 84" in step or "WGS_1984" in step for step in way[3].split(" + ")) > 1


def name_of(crs):
    return f"{crs['id']['authority']}:{crs['id']['code']}"


def lines_of(found, source, target):
    """The lines of a table of shifts. Each has a box and the parameters there, and the last one is for elsewhere."""
    known = trusted(found, source, target)
    shifts = {at: shift_of(way[4], source, target) for at, way in enumerate(known)}
    ellipsoid = datum_of(source)["ellipsoid"]
    if all(is_nothing(shift) for shift in shifts.values()):
        # This only has to be said if there is another way, through WGS 84.
        return ["0 0 0"] if known and name_of(target) != "EPSG:4326" else []
    lines = []
    for box, at in in_order(known):
        text = parameters(shifts[at], centre(box, ellipsoid))
        lines.append((" ".join(number(value) for value in box) + " | " if extent(box) < 720 else "", text))
    lines.append(("", parameters(shifts[0], centre(known[0][1], ellipsoid))))
    # Whatever comes after a line without a box is never read, and neither is a box with the same shift as the end.
    end = next(at for at, (box, _) in enumerate(lines) if not box)
    lines = lines[: end + 1]
    while len(lines) > 1 and lines[-2][1] == lines[-1][1]:
        del lines[-2]
    return [box + text for box, text in lines]


# ---- The tables ----


def read(name):
    return CRS.from_user_input(name).to_json_dict()


def systems(pool):
    """All systems of EPSG and Esri as (number, authority, whether it is outdated, PROJJSON)."""
    found = set()
    for authority in ("EPSG", "ESRI"):
        for info in query_crs_info(auth_name=authority, allow_deprecated=True):
            if info.type.name in KINDS:
                found.add((int(info.code), authority, info.deprecated))
    # Two numbers in the database mean something else for Esri than for EPSG.
    ours = {number for number, authority, _ in found if authority == "EPSG"}
    found = sorted(row for row in found if row[1] == "EPSG" or row[0] not in ours)
    texts = pool.imap(read, [f"{authority}:{number}" for number, authority, _ in found], 50)
    return [(*row, crs) for row, crs in zip(found, texts)]


def once(projected, all_systems):
    """The same map only once, with the number that is used most. The others only name that number."""

    def rank(system):
        code, authority, is_old, crs = system
        has_other_axes = re.search(r"\([zEN]+[-,][zEN]+\)$", crs["name"]) is not None
        return is_old, authority != "EPSG", has_other_axes, "UTM zone" not in crs["name"], code

    def map_of(text):
        """The same text for a cone if somebody else began with its other parallel."""
        words = text.split(" ")
        keys = MAPS.get(words[1], "").split(" ") if len(words) > 1 else []
        if words[1:2] in (["lcc"], ["aea"], ["eqdc"]):
            first, second = (2 + keys.index(key) for key in ("lat_1", "lat_2"))
            words[first], words[second] = sorted((words[first], words[second]), key=float)
        return " ".join(words)

    texts, best = {code: map_of(text) for code, text in projected}, {}
    for code, *_ in sorted(all_systems, key=rank):
        if code in texts:
            best.setdefault(texts[code], code)

    def line(code, text):
        # Those with heights already name another one.
        same = best[texts[int(text[1:])] if text[0] == "=" else texts[code]]
        return text if same == code else f"={same}"

    return [(code, line(code, text)) for code, text in projected]


def primaries(all_systems):
    """For each system in degrees, the number of the one that stands for all that only differ in their axes."""
    groups = collections.defaultdict(list)
    for code, authority, is_old, crs in all_systems:
        if crs["type"] == "GeographicCRS":
            axes = crs["coordinate_system"]["axis"]
            rank = (is_old, len(axes) != 2, unit_of(crs) != 1, authority != "EPSG", axes[0]["direction"] != "north", code)
            groups[identity(crs)].append((rank, code))
    return {key: min(group)[1] for key, group in groups.items()}


MORE_NAMES = {
    # EPSG has said ETRS89 for these until 2025, and most definitions in files still do. PROJ's database of another
    # version shows with which of them systems have been.
    **dict.fromkeys((9702, 10690, 10875, 11047, 11057, 11063, 11087, 11108), 4258),
    # The ellipsoid of Hughes for maps of ice, and Nepal Nagarkot.
    4054: 10345,
    104664: 6207,
}
"""Systems in degrees, and others that definitions may name for the same places."""


def also_called(database, all_systems, first, names, owners):
    """Systems in degrees that mean the same as another one, and are only in the dataset for another reason: number of
    the system -> number of the other one."""
    by_code = {code: crs for code, _, _, crs in all_systems}
    found = dict(MORE_NAMES)
    # Such as NTF (Paris) and NTF.
    query = "select source_crs_code, target_crs_code from other_transformation where method_code = '9601'"
    for one, other in database.execute(query + " and auth_name = 'EPSG' order by code"):
        if identity(by_code[int(one)])[2] != "0":
            found.setdefault(int(one), int(other))
    # And those with the names and the ellipsoid of others.
    for code in set(first.values()) - set(names):
        others = {owners[name] for name in map(plain, (by_code[code]["name"], datum_of(by_code[code])["name"])) if name in owners}
        axes = axes_of(datum_of(by_code[code])["ellipsoid"])
        same = [other for other in others if math.dist(axes, axes_of(datum_of(by_code[other])["ellipsoid"])) < 1]
        if len(same) == 1 and identity(by_code[code])[2] == identity(by_code[same[0]])[2]:
            found[code] = same[0]
    return {code: other for code, other in found.items() if code in first.values() and other in first.values()}


def names_of(database, all_systems, first):
    """What the systems in degrees are called: number of the system -> names."""
    others = collections.defaultdict(list)
    query = "select table_name, auth_name, code, alt_name, source from alias_name where table_name like 'geodetic_%'"
    for table, authority, code, name, source in database.execute(query):
        others[table, authority, str(code)].append((source.endswith("_OLD"), name))
    datums = {}
    query = "select auth_name, code, datum_auth_name, datum_code from geodetic_crs"
    for authority, code, datum_authority, datum in database.execute(query):
        datums[authority, str(code)] = datum_authority, str(datum)
    claims = collections.defaultdict(set)
    numbers = {}
    for code, authority, is_old, crs in all_systems:
        if crs["type"] != "GeographicCRS":
            continue
        number_of = first[identity(crs)]
        datum = datums[authority, str(code)]
        if code == number_of:
            numbers[code] = datum[1] if datum[1].isdigit() else "0"
        for table, key, name in (
            ("geodetic_crs", (authority, str(code)), crs["name"]),
            ("geodetic_datum", datum, datum_of(crs)["name"]),
        ):
            for rank, other in [(0, name), *((1 + is_outdated, other) for is_outdated, other in others[table, *key])]:
                if not re.search(r"lat[ -]?lon|lon[ -]?lat|[ _(]3D|^not specified", other, re.IGNORECASE):
                    claims[plain(other)].add((is_old, rank, authority != "EPSG", number_of))
    names = collections.defaultdict(list)
    for name, wanted in sorted(claims.items()):
        best = min(wanted)
        rivals = {claim[3] for claim in wanted if claim[:3] == best[:3]}
        if len(rivals) > 1:
            print(f"{name} could be any of {sorted(rivals)}", file=sys.stderr)
        else:
            names[best[3]].append(name)
    return names, numbers


def area_of(crs):
    return [crs["bbox"][key] for key in BOX] if "bbox" in crs else [-180, -90, 180, 90]


def middle(box):
    west, south, east, north = box
    longitude = (west + east + (360 if west > east else 0)) / 2
    return (longitude + 180) % 360 - 180, (south + north) / 2


def overlap(one, two):
    """The area that two systems have in common."""
    (west, south, east, north), other = one, two
    pieces = []
    for turn in (-360, 0, 360):
        low, high = other[0] + turn, other[2] + turn + (360 if other[0] > other[2] else 0)
        low, high = max(low, west), min(high, east + (360 if west > east else 0))
        if low < high:
            pieces.append((high - low, low, high))
    low, high = max(south, other[1]), min(north, other[3])
    if not pieces or low >= high:
        return None
    _, west, east = max(pieces)
    return west, low, east, high


@functools.lru_cache(None)
def around_wgs84(name):
    """The ways from a system to WGS 84 and back."""
    there = Transformer.from_crs(name, "EPSG:4326", always_xy=True)
    return there, Transformer.from_crs("EPSG:4326", name, always_xy=True)


def distance(pair):
    """How far the way through WGS 84 is from the direct one, in metres."""
    (one, box), (two, other) = pair
    common = overlap(box, other)
    if common is None:
        return None
    west, south, east, north = common
    parts = [0.02, 0.2, 0.4, 0.6, 0.8, 0.98]
    x = [(west + (east - west) * part + 180) % 360 - 180 for part in parts for _ in parts]
    y = [south + (north - south) * part for _ in parts for part in parts]
    try:
        there = Transformer.from_crs(one, two, always_xy=True).transform(x, y)
        around = around_wgs84(two)[1].transform(*around_wgs84(one)[0].transform(x, y))
    except pyproj.exceptions.ProjError:
        return None
    far = 0
    for a, b, c, d in zip(*there, *around):
        east = ((a - c + 180) % 360 - 180) * math.cos(math.radians(b))
        far = max(far, math.hypot(east, b - d) * 111320)
    return (one, two), far


def header(text, script="crs_tables.py"):
    version = f"PROJ {pyproj.proj_version_str}"
    source = " and ".join(f"{name} {pyproj.database.get_database_metadata(f'{name}.VERSION')}" for name in ("EPSG", "ESRI"))
    lines = [
        f"Made by scripts/{script} from the database of {version}, which has {source}.",
        "IOGP owns the EPSG dataset, and its terms of use are in third_party/notices/data.",
        *text.splitlines(),
    ]
    return "".join(f"# {line}".rstrip() + "\n" for line in lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--output", type=pathlib.Path, default=pathlib.Path(__file__).parents[1] / "src" / "crs")
    parser.add_argument("--work", type=pathlib.Path, help="folder that keeps what PROJ said, for the next time")
    options = parser.parse_args()

    def kept(name, make):
        path = options.work and options.work / f"{name}.json"
        if path and path.exists():
            return json.loads(path.read_text())
        found = make()
        if path:
            path.write_text(json.dumps(found))
        return found

    path = pathlib.Path(pyproj.datadir.get_data_dir()) / "proj.db"
    database = sqlite3.connect(f"{path.as_uri()}?mode=ro", uri=True)
    with multiprocessing.Pool() as pool:
        all_systems = kept("systems", lambda: systems(pool))
        first = primaries(all_systems)
        by_code = {code: crs for code, _, _, crs in all_systems}
        names, datums = names_of(database, all_systems, first)
        by_name = {name: code for code, group in names.items() for name in group}
        also = also_called(database, all_systems, first, names, by_name)

        def number_of(crs):
            """The number that stands for a system in degrees."""
            known = first.get(identity(crs))
            if known is None:
                # Some systems of Esri say which datum they have, but not as the others do.
                known = by_name.get(identity(crs)[0]) or by_name[plain(crs["name"])]
                sizes = [axes_of(datum_of(system)["ellipsoid"]) for system in (crs, by_code[known])]
                assert all(abs(a - b) < 0.01 for a, b in zip(*sizes)), crs["name"]
            return known

        projected, geographic, left_out = [], [], collections.Counter()
        query = "select auth_name, code, horiz_crs_code from compound_crs"
        level = {(authority, str(code)): same for authority, code, same in database.execute(query)}
        for code, authority, _, crs in all_systems:
            if crs["type"] == "CompoundCRS":
                same = int(level[authority, str(code)])
                if by_code[same]["type"] == "GeographicCRS":
                    geographic.append((code, f"={first[identity(by_code[same])]}"))
                else:
                    projected.append((code, f"={same}"))
            elif crs["type"] == "GeographicCRS":
                same, unit = first[identity(crs)], number(unit_of(crs))
                if same != code:
                    geographic.append((code, f"={same}" + (f" {unit}" if unit != number(unit_of(by_code[same])) else "")))
                    continue
                _, (a, second), meridian = identity(crs)
                other = f" ~{also[code]}" if code in also else ""
                words = f"{datums[code]} {a} {second} {meridian} {unit} {','.join(names.get(code, []))}{other}"
                geographic.append((code, words.rstrip()))
            else:
                base, found = number_of(crs["base_crs"]), projection(crs)
                if base is None or found is None:
                    left_out[crs["conversion"]["method"]["name"]] += 1
                    continue
                name, values, unit, points = found
                unit = {FOOT: "ft", SURVEY_FOOT: "us-ft"}.get(unit, number(unit))
                more = "" if (unit, points) == ("1", "en") else f" {unit}" + (f" {points}" if points != "en" else "")
                projected.append((code, f"{base} {name} {' '.join(map(number, values))}{more}"))
        known = {code for code, _ in projected}
        for code, text in list(projected):
            if text.startswith("=") and int(text[1:]) not in known:
                projected.remove((code, text))
                left_out["compound"] += 1
        projected = once(projected, all_systems)

        # What PROJ knows about each system and WGS 84.
        groups = collections.defaultdict(list)
        for code, _, _, crs in all_systems:
            if crs["type"] == "GeographicCRS" and first[identity(crs)] != 4326:
                groups[first[identity(crs)]].append(code)
        codes = sorted(groups)
        places = {code: middle(area_of(by_code[code])) for group in groups.values() for code in group}
        same = [
            [(name_of(by_code[code]), places[code]) for code in [first_one, *sorted(set(group) - {first_one})]]
            for first_one, group in sorted(groups.items())
        ]
        around = kept("wgs84", lambda: list(pool.imap(best_ways, same, 10)))
        shifts = collections.defaultdict(list)
        # The system that PROJ knows a way for, out of those that are the same.
        speakers = {code: pair[0] for code, (pair, _) in zip(codes, around)}
        numbers = {"EPSG:4326": 4326} | {name: code for code, name in speakers.items()}

        def add(one, two, found):
            one, two = numbers[one], numbers[two]
            lines = lines_of(found, by_code[one], by_code[two])
            if lines:
                shifts[two, "\n".join(lines)].append(one)

        for (one, two), found in around:
            add(one, two, found)
        has_way = {name for (name, _), found in around if not all(map(is_made_up, found))}
        # And where the way from one to another is not the one through WGS 84. PROJ does not know much about systems
        # that move with the continents, and says that they are the same as any other.
        fixed = [code for code in codes if datum_of(by_code[code]).get("type") != "DynamicGeodeticReferenceFrame"]
        areas = {speakers[code]: area_of(by_code[code]) for code in fixed if "bbox" in by_code[code]}
        pairs = itertools.combinations(areas.items(), 2)
        found = kept("distances", lambda: [row for row in pool.imap(distance, pairs, 200) if row and row[1] > 0.1])
        jobs = [(one, two, middle(overlap(areas[one], areas[two]))) for (one, two), _ in found]
        direct = kept("direct", lambda: list(pool.imap(ways, jobs, 10)))
        for pair, found in direct:
            known = [way for way in found if not is_made_up(way)]
            if not known or all(map(is_around, known)) and has_way.issuperset(pair):
                continue
            # The way with fewer steps that are inverted, which PROJ only does almost exactly.
            one, two = pair
            _, back = ways((two, one, middle(overlap(areas[one], areas[two]))))
            some = [(pair, found), (pair[::-1], back)]
            some.sort(key=lambda row: sum(" inv proj=helmert" in way[4] for way in row[1]))
            for pair, found in some:
                try:
                    add(*pair, found)
                    break
                except ValueError as error:
                    print(pair, error, file=sys.stderr)
    print("left out:", dict(left_out), file=sys.stderr)

    options.output.mkdir(exist_ok=True)
    kinds = "\n".join(f"  {name} {keys}" for name, keys in MAPS.items())
    text = "".join(f"{code} {text}\n" for code, text in sorted(projected))
    (options.output / "projected.txt").write_text(
        header(
            "Number, the system in degrees that it is based on, the projection with its parameters, the unit if it is not\n"
            "metres, and where x and y point if that is not east and north. Or a number, and the one with the same map.\n"
            f"The parameters are in degrees, and offsets in the unit of the system:\n{kinds}"
        )
        + text
    )
    text = "".join(f"{code} {text}\n" for code, text in sorted(geographic))
    (options.output / "geographic.txt").write_text(
        header(
            "Number, the one of its datum, the longer half axis in metres, the shorter one or the inverse flattening, the\n"
            "prime meridian in degrees, the degrees in its unit, names of the system and its datum, and another system\n"
            "that definitions name for the same places. Or a number and the one of a system with the same datum, and the\n"
            "degrees in its unit if they differ."
        )
        + text
    )
    text = "".join(
        f"{' '.join(map(str, sorted(some)))} > {to}\n{lines}\n"
        for (to, lines), some in sorted(shifts.items(), key=lambda row: (row[0][0] != 4326, min(row[1]), row[0][0]))
    )
    (options.output / "shifts.txt").write_text(
        header(
            "Systems in degrees, and another one that they are moved to by the lines that follow. Such a line has the box\n"
            "in degrees, west to east of Greenwich, for which it is meant, and the first one with a place in it counts. The\n"
            "last one does not have a box. Then there are x, y and z in metres, turns in arc-seconds and a scale in parts\n"
            "per million as in a position vector transformation, degrees to add to the longitude and latitude before, and\n"
            "the ellipsoid that they are on after that. Or there are three rows of a matrix, and x, y and z in metres.\n"
            "Systems that are not here are the same as WGS 84, or nobody knows better.\n"
            "In Kosovo (3906 and 9140) and Thailand (4240), some of these are not the ones of EPSG. The script says why."
        )
        + text
    )


if __name__ == "__main__":
    main()
