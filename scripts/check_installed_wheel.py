#!/usr/bin/env python3
"""Check an installed Skarve wheel with nothing but the standard library of Python.

Run it outside a checkout, with the Python that Skarve was installed for. It writes a small raster,
measures zones on it with the package and with the CLI, and compares the results with sums over the
pixels.
"""
from __future__ import annotations

import json
import math
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import sysconfig
import tempfile
import zlib

WIDTH, HEIGHT, PIXEL, LEFT, TOP, NODATA = 300, 200, 10.0, 500_000.0, 5_600_000.0, -9999.0


def value(column: int, row: int) -> float:
    return NODATA if (column + row) % 11 == 0 else column % 17 + row / 4


def write_raster(path: Path) -> None:
    """A GeoTIFF file in EPSG:32631 with compressed strips of 16 rows."""
    strips = []
    for first in range(0, HEIGHT, 16):
        rows = range(first, min(first + 16, HEIGHT))
        values = [value(column, row) for row in rows for column in range(WIDTH)]
        strips.append(zlib.compress(struct.pack(f"<{len(values)}f", *values)))
    keys = (1, 1, 0, 3, 1024, 0, 1, 1, 1025, 0, 1, 1, 3072, 0, 1, 32631)
    offsets, at = [], 8
    for strip in strips:
        offsets.append(at)
        at += len(strip) + len(strip) % 2
    tags = [
        (256, "I", (WIDTH,)),
        (257, "I", (HEIGHT,)),
        (258, "H", (32,)),
        (259, "H", (8,)),
        (262, "H", (1,)),
        (273, "I", offsets),
        (277, "H", (1,)),
        (278, "I", (16,)),
        (279, "I", [len(strip) for strip in strips]),
        (339, "H", (3,)),
        (33550, "d", (PIXEL, PIXEL, 0.0)),
        (33922, "d", (0.0, 0.0, 0.0, LEFT, TOP, 0.0)),
        (34735, "H", keys),
        (42113, "s", b"-9999\0"),
    ]
    entries, more = [], b""
    after = at + 2 + 12 * len(tags) + 4
    for tag, kind, values in tags:
        data = values if kind == "s" else struct.pack(f"<{len(values)}{kind}", *values)
        number = {"s": 2, "H": 3, "I": 4, "d": 12}[kind]
        if len(data) <= 4:
            place = data.ljust(4, b"\0")
        else:
            place = struct.pack("<I", after + len(more))
            more += data + b"\0" * (len(data) % 2)
        entries.append(struct.pack("<HHI", tag, number, len(values)) + place)
    with path.open("wb") as file:
        file.write(b"II*\0" + struct.pack("<I", at))
        for strip in strips:
            file.write(strip + b"\0" * (len(strip) % 2))
        file.write(struct.pack("<H", len(tags)) + b"".join(entries) + bytes(4) + more)


def box(x0: float, y0: float, x1: float, y1: float) -> dict:
    """A rectangle, in columns and rows of the raster."""
    corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)]
    return {"type": "Polygon", "coordinates": [[(LEFT + PIXEL * x, TOP - PIXEL * y) for x, y in corners]]}


def expected(x0: float, y0: float, x1: float, y1: float) -> dict:
    count = total = 0.0
    found = []
    for row in range(int(y0), int(-(-y1 // 1))):
        for column in range(int(x0), int(-(-x1 // 1))):
            covered = (min(x1, column + 1) - max(x0, column)) * (min(y1, row + 1) - max(y0, row))
            if value(column, row) != NODATA:
                count += covered
                total += covered * value(column, row)
                found.append(value(column, row))
    return {"count": count, "mean": total / count, "min": min(found), "max": max(found)}


def compare(found: dict, right: dict, tolerance: float = 1e-9) -> None:
    if not isinstance(found, dict) or found.keys() != right.keys():
        raise SystemExit(f"expected the fields {list(right)}, got {found}")
    for name, number in right.items():
        value = found[name]
        limit = tolerance * max(1, abs(number))
        if type(value) not in (int, float) or not math.isfinite(value) or abs(value - number) > limit:
            raise SystemExit(f"{name} is {value}, but should be {number}")


def compare_rows(found: list, right: list) -> None:
    if not isinstance(found, list) or len(found) != len(right):
        raise SystemExit(f"expected one row for each of {len(right)} zones, got {found}")
    for row, expected_row in zip(found, right):
        compare(row, expected_row)


def main() -> None:
    # `check_npm_packages.py` uses the functions above without it.
    import skarve

    home = Path(skarve.__file__).resolve().parent
    if not (home / "_native").is_dir():
        raise SystemExit(f"{home} is not an installed wheel")
    zones = [(3, 4, 40, 30), (0.5, 0.25, 299.75, 199.5), (100.1, 50.2, 100.7, 50.9)]
    stats = ["count", "mean", "min", "max"]
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        raster = Path(folder) / "raster.tif"
        write_raster(raster)
        shapes = [box(*zone) for zone in zones]
        results = [
            skarve.zonal_stats(shapes, str(raster), stats, output="records", threads=threads) for threads in (1, 2)
        ]
        rows = [expected(*zone) for zone in zones]
        for result in results:
            compare_rows(result, rows)
        if results[0] != results[1]:
            raise SystemExit("the number of threads changes the results")

        # In degrees, near 3° E and 50.5° N. It has 0.39 square kilometers, of which 9 % have no data.
        around = [[3.01, 50.54], [3.02, 50.54], [3.02, 50.545], [3.01, 50.545], [3.01, 50.54]]
        [moved] = skarve.zonal_stats(
            [{"type": "Polygon", "coordinates": [around]}], str(raster), ["area", "count", "coverage"],
            crs="EPSG:4326", reproject=True, output="records",
        )
        if not (3.0e5 < moved["area"] < 4.0e5 and 3500 < moved["count"] < 3700 and 0.9 < moved["coverage"] < 0.92):
            raise SystemExit(f"a zone in degrees gives {moved}")

        scripts = Path(sysconfig.get_path("scripts"))
        command = shutil.which("skarve", path=str(scripts)) or shutil.which("skarve")
        if command is None:
            raise SystemExit("the command skarve is not installed")
        import re
        version = subprocess.check_output([command, "--version"], text=True).split()[1]
        pep_version = re.sub(
            r"-(alpha|beta|rc)\.(\d+)$",
            lambda m: {"alpha": "a", "beta": "b", "rc": "rc"}[m[1]] + m[2],
            version,
        )
        if pep_version != skarve.__version__:
            raise SystemExit(f"the command has version {version}, and the package {skarve.__version__}")
        zone = Path(folder) / "zone.json"
        zone.write_text(json.dumps(shapes[0]), encoding="utf-8")
        answer = subprocess.check_output(
            [command, "carve", str(raster), str(zone), "--crs", "EPSG:32631", "--bands", "0", "--metrics", "sum,mean"],
            text=True,
        )
        result = json.loads(answer)
        [band] = result.get("result", result)["bands"]
        compare(
            {"mean": band["coverage_weighted_mean"], "sum": band["fractional_sum"]},
            {"mean": rows[0]["mean"], "sum": rows[0]["mean"] * rows[0]["count"]},
        )
        gp_enabled = False
        try:
            skarve.inspect_geoparquet(str(Path(folder) / "__missing__.parquet"))
        except skarve.EngineError as exc:
            if "built without" in str(exc):
                raise SystemExit(f"GeoParquet 2.0 feature missing from installed wheel: {exc}")
            gp_enabled = True
        if not gp_enabled:
            raise SystemExit("unexpected inspect_geoparquet success on missing file")
    print(f"Skarve {version} works with Python {sys.version.split()[0]} on {sysconfig.get_platform()}")


if __name__ == "__main__":
    main()
