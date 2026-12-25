"""Shapefiles, GeoPackages and FlatGeobuf files: the engine reads them itself, as GDAL and GeoPandas do."""

import datetime as dt
import gzip
import json
import shutil
import sqlite3
import warnings
import zipfile

import geopandas as gpd
import numpy as np
import pandas as pd
import pyarrow as pa
import pyogrio
import pytest
import shapely
from shapely.geometry import MultiPolygon, box

from skarve import EngineError, RequestError, zonal_stats
from skarve.zones import read_zones

RASTER = np.arange(100, dtype="f4").reshape(10, 10)
# A pixel is 1 wide, and the raster covers 0 to 10 in both directions.
PLACE = {"transform": (0, 1, 0, 10, 0, -1)}
SUFFIXES = ("gpkg", "fgb", "shp")
UTC = dt.timezone.utc


@pytest.fixture(autouse=True)
def warnings_are_errors():
    with warnings.catch_warnings():
        warnings.simplefilter("error", UserWarning)
        yield


def measure(zones, **options):
    return zonal_stats(zones, RASTER, "count sum mean", **{"output": "records", **PLACE, **options})


def outlines():
    """Zones with a hole, with an island in a lake, with several parts, and one without an outline."""
    lake = box(0.5, 0.5, 8, 8).difference(box(1.5, 1.5, 7, 7))
    return [
        box(1, 1, 3.5, 3.5),
        box(2, 2, 9, 9).difference(box(3, 3, 5.5, 6)),
        MultiPolygon([lake, box(3, 3, 4.5, 6), box(8.5, 0, 9.5, 1)]),
        None,
        MultiPolygon([box(0, 0, 1, 1), box(1, 1, 2, 2), box(4, 4, 6, 6)]),
    ]


def table():
    """An Arrow table with columns of all types, in which something is missing in each."""
    columns = {
        "name": pa.array(["a", "é 日本", None, "", "with \"quotes\",\n and lines"]),
        "whole": pa.array([1, -(2**31), None, 2**31 - 1, 0], pa.int32()),
        "long": pa.array([1, -(2**62), None, 2**62, 0], pa.int64()),
        "real": pa.array([0.1, -123456.75, None, 1e-9, float("nan")]),
        "single": pa.array([0.1, 1e6, None, -2.5, 7], pa.float32()),
        "yes": pa.array([True, False, None, True, False]),
        "day": pa.array([dt.date(2024, 2, 3), dt.date(1066, 10, 14), None, dt.date(9999, 12, 31), dt.date(1900, 1, 1)]),
        "nothing": pa.array([None] * 5, pa.string()),
    }
    return pa.table({"geom": pa.array(shapely.to_wkb(outlines()), pa.binary()), **columns})


def write(content, path, **options):
    options = {"geometry_type": "Unknown" if path.suffix != ".shp" else "Polygon", "crs": "EPSG:3857", **options}
    if path.suffix == ".fgb":
        # Its index has no place for a missing outline.
        options["SPATIAL_INDEX"] = "NO"
    if path.suffix == ".shp":
        options["encoding"] = "UTF-8"
    pyogrio.write_arrow(content, path, geometry_name="geom", **options)
    return path


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_all_types_of_values(tmp_path, suffix):
    path = write(table(), tmp_path / f"zones.{suffix}")
    found = measure(path, include=True)
    expected = table().drop_columns("geom").to_pydict()
    # Not a number is missing.
    expected["real"][4] = None
    if suffix == "shp":
        # Empty texts are missing, and what does not fit is shorter.
        expected["name"][3] = None
    if suffix == "fgb":
        expected["day"] = [day and dt.datetime(day.year, day.month, day.day) for day in expected["day"]]
    for name, values in expected.items():
        if name in ("single", "long", "real"):
            assert [row[name] for row in found] == pytest.approx(values, rel=1e-6)
        else:
            assert [row[name] for row in found] == values, name
    if suffix != "shp":
        # Every digit, and those of a small number are not more than it has.
        assert [row["long"] for row in found] == expected["long"]
        assert [row["single"] for row in found] == [0.1, 1e6, None, -2.5, 7]
    statistics = measure(outlines())
    assert [{name: row[name] for name in ("count", "sum", "mean")} for row in found] == statistics
    assert statistics[2]["count"] == pytest.approx(7.5**2 - 5.5**2 + 1.5 * 3 + 1)


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_the_same_as_geopandas(tmp_path, suffix):
    """With numbers of zones that need several pages, levels and groups, in all forms of the result."""
    count = 3000
    x, y = np.divmod(np.arange(count) % 100, 10)
    size = np.linspace(0.1, 1, count)
    frame = gpd.GeoDataFrame(
        {"n": range(count), "text": [f"{i}" * (i % 300) for i in range(count)], "time": pd.Timestamp("2024-02-03 04:05:06.7")},
        geometry=shapely.box(x, y, x + size, y + size),
        crs="EPSG:3857",
    )
    path = tmp_path / f"zones.{suffix}"
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        frame.to_file(path, encoding="utf-8" if suffix == "shp" else None)
        expected = gpd.read_file(path)
    for output in ("pandas", "geopandas"):
        ours = zonal_stats(path, RASTER, "sum", include=True, output=output, **PLACE)
        theirs = zonal_stats(expected, RASTER, "sum", include=True, output=output, **PLACE)
        for name in ("n", "text", "time"):
            pd.testing.assert_series_equal(ours[name], theirs[name], check_dtype=False, check_index_type=False)
        # In a sum, the order of the additions is the same.
        assert ours["sum"].tolist() == theirs["sum"].tolist()
    assert ours.crs == expected.crs
    assert shapely.equals_exact(shapely.normalize(ours.geometry.values), shapely.normalize(expected.geometry.values)).all()


@pytest.mark.parametrize("suffix", ["gpkg", "fgb", "geojson"])
def test_outlines_without_any_place(tmp_path, suffix):
    """Nothing is left of a zone, for example where two of them only touch."""
    empty = [shapely.from_wkt(f"{name} EMPTY") for name in (
        "POINT", "LINESTRING", "POLYGON", "MULTIPOINT", "MULTILINESTRING", "MULTIPOLYGON", "GEOMETRYCOLLECTION")]
    frame = gpd.GeoDataFrame(geometry=[box(1, 1, 2, 2), *empty], crs="EPSG:4326")
    expected = [1] + [0] * len(empty)
    assert [row["count"] for row in measure(frame)] == expected
    path = tmp_path / f"zones.{suffix}"
    frame.to_file(path, **({"SPATIAL_INDEX": "NO"} if suffix == "fgb" else {}))
    assert [row["count"] for row in measure(path)] == expected
    found = measure(path, output="geopandas").geometry
    assert found.iloc[0].equals(box(1, 1, 2, 2))
    assert all(outline is None or outline.is_empty for outline in found[1:])


def test_heights(tmp_path):
    """They do not change the statistics, and are there again when the outlines are part of the result."""
    flat = [box(1, 1, 3.5, 3.5), MultiPolygon([box(0, 0, 1, 1), box(4, 4, 6, 6)])]
    frame = gpd.GeoDataFrame(geometry=[shapely.force_3d(zone, i + 0.5) for i, zone in enumerate(flat)], crs="EPSG:3857")
    for suffix in (*SUFFIXES, "geojson"):
        path = tmp_path / f"zones.{suffix}"
        # With an index, a FlatGeobuf file has the zones in another order.
        frame.to_file(path, **{"SPATIAL_INDEX": "NO"} if suffix == "fgb" else {})
        assert measure(path, crs="EPSG:3857") == measure(flat, crs="EPSG:3857")
        found = {
            "geopandas": measure(path, crs="EPSG:3857", output="geopandas").geometry,
            "geojson": measure(path, crs="EPSG:3857", output="geojson")["features"],
        }
        found["geojson"] = [shapely.geometry.shape(feature["geometry"]) for feature in found["geojson"]]
        for zones in found.values():
            zones = shapely.normalize(list(zones))
            assert shapely.get_coordinates(zones, include_z=True)[:, 2].tolist() == [0.5] * 5 + [1.5] * 10
            assert shapely.equals(zones, flat).all()


@pytest.mark.parametrize("suffix", SUFFIXES)
def test_files_in_zip_files_and_on_servers(tmp_path, serve, suffix):
    path = write(table().drop_columns(["nothing"]), tmp_path / f"zones.{suffix}", crs="EPSG:4326")
    expected = measure(path, include=True)
    archive = tmp_path / "zones.zip"
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as file:
        file.writestr("a folder/readme.txt", "Nothing to see here.")
        file.writestr("__MACOSX/a folder/._zones.shp", b"\0\5\x16\7")
        for part in tmp_path.glob("zones.*"):
            if part != archive:
                # Capital letters, as some programs write them.
                file.write(part, f"a folder/{part.name.upper()}")
    assert measure(archive, include=True) == expected
    server = serve(tmp_path)
    for name in (path.name, "zones.zip"):
        for query in ("", "?key=1&x=a.b"):
            found = measure(f"{server}/{name}{query}", include=True, crs="EPSG:4326")
            assert found == expected


def test_layers_in_zip_files(tmp_path):
    """The name of a file in a ZIP file can also be that of a layer in it."""
    for name in ("first", "zones"):
        rows = table().slice(0, 2) if name == "first" else table()
        write(rows, tmp_path / "zones.gpkg", layer=name, append=name != "first")
    with zipfile.ZipFile(tmp_path / "a.zip", "w") as file:
        file.write(tmp_path / "zones.gpkg", "zones.gpkg")
        file.write(tmp_path / "zones.gpkg", "other.gpkg")
    with zipfile.ZipFile(tmp_path / "b.zip", "w") as file:
        file.write(tmp_path / "zones.gpkg", "other.gpkg")
    assert len(measure(tmp_path / "a.zip", layer="zones")) == 5
    assert len(measure(tmp_path / "b.zip", layer="zones")) == 5
    assert len(measure(tmp_path / "b.zip", layer="first")) == 2
    # No layer has this name, so it is that of the file.
    with pytest.warns(UserWarning, match="the zones are those of the first layer, first"):
        assert len(measure(tmp_path / "b.zip", layer="other")) == 2
    with pytest.raises(RequestError, match="there is no layer third; there are first, zones"):
        measure(tmp_path / "b.zip", layer="third")


def test_layers(tmp_path):
    path = tmp_path / "zones.gpkg"
    first, second = (gpd.GeoDataFrame({"n": [n]}, geometry=[box(0, 0, n, n)], crs="EPSG:3857") for n in (1, 2))
    first.to_file(path, layer="One")
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        second.to_file(path, layer="two of them")
        pyogrio.write_dataframe(pd.DataFrame({"n": [3]}), path, layer="table")
    assert measure(path, include="n", layer="two of them")[0]["count"] == 4
    assert measure(path, include="n", layer="one")[0]["count"] == 1
    with pytest.warns(UserWarning, match="^the zones have no outlines, so there is nothing to measure$"):
        found = measure(path, include="n", layer="table")
    assert found == [{"n": 3, "count": 0, "sum": 0, "mean": None}]
    with pytest.warns(UserWarning, match="those of the first layer, One. `layer` can choose another one: two of them$"):
        assert measure(path, include="n")[0]["count"] == 1
    with pytest.raises(RequestError, match="there is no layer three; there are One, two of them, table"):
        measure(path, layer="three")
    # In a ZIP file, the layers are those of the file, or the files.
    archive = tmp_path / "zones.zip"
    with zipfile.ZipFile(archive, "w") as file:
        file.write(path, "some.gpkg")
    assert measure(archive, layer="two of them")[0]["count"] == 4
    first.to_file(tmp_path / "small.shp")
    second.to_file(tmp_path / "large.shp")
    with zipfile.ZipFile(archive, "w") as file:
        for part in sorted(tmp_path.glob("small.*")) + sorted(tmp_path.glob("large.*")):
            file.write(part, f"{part.stem}/{part.name}")
    assert measure(archive, layer="large")[0]["count"] == 4
    with pytest.warns(UserWarning, match="those of the first layer, small. `layer` can choose another one: large$"):
        assert measure(archive)[0]["count"] == 1
    with pytest.raises(RequestError, match="there is no layer medium; there are small, large"):
        measure(archive, layer="medium")


def test_crs(tmp_path):
    for code in ("EPSG:3857", "EPSG:32633", "EPSG:4326"):
        for suffix in SUFFIXES:
            path = tmp_path / f"zones.{suffix}"
            gpd.GeoDataFrame(geometry=[box(1, 1, 3, 3)], crs=code).to_file(path)
            assert read_zones(path, None, []).crs == code
            with pytest.raises(ValueError, match=f"the zones are in {code}, and not in EPSG:3035"):
                measure(path, crs="EPSG:3035")
    # Shapefiles describe it without a code, and other programs than GDAL do so in GeoPackages.
    wkt = (tmp_path / "zones.prj").read_text()
    assert "EPSG" not in wkt
    # Without a CRS, the zones are in that of the raster.
    for suffix in SUFFIXES:
        path = tmp_path / f"none.{suffix}"
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            gpd.GeoDataFrame(geometry=[box(1, 1, 3, 3)]).to_file(path)
        assert read_zones(path, None, []).crs is None


def test_shapefiles_of_all_programs(tmp_path):
    path = write(table(), tmp_path / "zones.shp")
    expected = measure(path, include=True)
    # Without the file that says where each outline begins.
    (tmp_path / "zones.shx").rename(tmp_path / "gone")
    assert measure(path, include=True) == expected
    # Without the properties, or the CRS.
    dbf = (tmp_path / "zones.dbf").read_bytes()
    (tmp_path / "zones.dbf").unlink()
    (tmp_path / "zones.prj").unlink()
    assert measure(path) == measure(outlines())
    with pytest.raises(RequestError, match="the zones have no column name, and no others"):
        measure(path, include="name")
    # A row that was deleted takes its outline with it.
    size, start = int.from_bytes(dbf[10:12], "little"), int.from_bytes(dbf[8:10], "little")
    changed = bytearray(dbf)
    changed[start + size] = ord("*")
    (tmp_path / "zones.dbf").write_bytes(changed)
    assert measure(path, include=True) == [expected[0], *expected[2:]]
    assert len(measure(path)) == 4
    # With another number of rows, nobody knows which belongs to which outline.
    changed = bytearray(dbf)
    changed[4] = 4
    (tmp_path / "zones.dbf").write_bytes(changed)
    with pytest.raises(EngineError, match="there are 5 outlines, but 4 rows in the .dbf file"):
        measure(path, include="name")


@pytest.mark.parametrize(
    ("codec", "name", "language"),
    [("cp1252", "ANSI 1252", 0), ("cp1251", "1251", 0), ("iso8859-2", "ISO 88592", 0), ("cp850", None, 0x13 - 0x11),
     ("cp1250", None, 0xC8), ("shift_jis", "SJIS", 0), ("cp437", "OEM 437", 0), ("utf-8", None, 0), ("cp1252", None, 0)],
)
def test_encodings_of_shapefiles(tmp_path, codec, name, language):
    text = {"cp1251": "Привет", "shift_jis": "日本語", "iso8859-2": "Łódź", "cp1250": "Łódź"}.get(codec, "Zürich é")
    frame = gpd.GeoDataFrame({"text": ["ascii"]}, geometry=[box(1, 1, 2, 2)], crs="EPSG:3857")
    frame.to_file(tmp_path / "zones.shp")
    dbf = bytearray((tmp_path / "zones.dbf").read_bytes())
    start = int.from_bytes(dbf[8:10], "little")
    dbf[start + 1:start + 31] = text.encode(codec).ljust(30)
    dbf[29] = language
    (tmp_path / "zones.dbf").write_bytes(dbf)
    (tmp_path / "zones.cpg").unlink(missing_ok=True)
    if name:
        (tmp_path / "zones.cpg").write_text(name)
    assert measure(tmp_path / "zones.shp", include=True)[0]["text"] == text


@pytest.mark.parametrize("text", ["Bogotá", "Saint-André", "Weiß", "LULEÅ"])
def test_letters_at_the_end_of_names(tmp_path, text):
    """A name in Windows-1252 can end as if a letter in UTF-8 had been cut in two."""
    frame = gpd.GeoDataFrame({"text": ["ascii"]}, geometry=[box(1, 1, 2, 2)], crs="EPSG:3857")
    frame.to_file(tmp_path / "zones.shp")
    dbf = bytearray((tmp_path / "zones.dbf").read_bytes())
    start = int.from_bytes(dbf[8:10], "little")
    dbf[start + 1:start + 31] = text.encode("cp1252").ljust(30)
    dbf[29] = 0
    (tmp_path / "zones.dbf").write_bytes(dbf)
    (tmp_path / "zones.cpg").unlink(missing_ok=True)
    assert measure(tmp_path / "zones.shp", include=True)[0]["text"] == text


def test_shapefiles_with_values_that_are_not_text(tmp_path):
    """Without an error, a 0 among the bytes of a number would end its text, so that it is missing."""
    frame = gpd.GeoDataFrame({"text": ["1234"], "n": [7]}, geometry=[box(1, 1, 2, 2)], crs="EPSG:3857")
    frame.to_file(tmp_path / "zones.shp")
    dbf = bytearray((tmp_path / "zones.dbf").read_bytes())
    start = int.from_bytes(dbf[8:10], "little")
    dbf[start + 1:start + 5] = (256).to_bytes(4, "little")
    for kind in "IOBYT@+M":
        dbf[32 + 11] = ord(kind)
        (tmp_path / "zones.dbf").write_bytes(dbf)
        with pytest.raises(EngineError, match=f"the column text has values of type [{kind}], which cannot be read"):
            measure(tmp_path / "zones.shp", include=True)
        assert measure(tmp_path / "zones.shp", include="n") == [{"n": 7, "count": 1, "sum": 81, "mean": 81}]


def rebuild(source, path, *pragmas, change=()):
    """Copy a GeoPackage table by table into a new file with other settings."""
    old, new = sqlite3.connect(source), sqlite3.connect(path)
    for pragma in pragmas:
        new.execute(f"PRAGMA {pragma}")
    tables = old.execute("SELECT name, sql FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%' "
                         "AND name NOT LIKE 'rtree_%'")
    for name, sql in tables.fetchall():
        new.execute(sql)
        rows = old.execute(f'SELECT * FROM "{name}"').fetchall()
        if rows:
            new.executemany(f'INSERT INTO "{name}" VALUES ({",".join("?" * len(rows[0]))})', rows)
    new.commit()
    for statement in change:
        new.execute(statement)
        new.commit()
    old.close()
    return new


def test_geopackages_of_all_programs(tmp_path):
    source = write(table(), tmp_path / "zones.gpkg")
    expected = measure(source, include=True)
    path = tmp_path / "other.gpkg"
    for pragmas in (["page_size = 512"], ["page_size = 65536"], ["encoding = 'UTF-16le'"], ["encoding = 'UTF-16be'"]):
        rebuild(source, path, *pragmas).close()
        assert measure(path, include=True, layer="zones") == expected
        path.unlink()
    changes = [
        "ALTER TABLE zones ADD COLUMN later TEXT DEFAULT 'it''s new'",
        "ALTER TABLE zones ADD COLUMN number DOUBLE DEFAULT -1",
        f"UPDATE zones SET name = '{'long' * 3000}', number = 2 WHERE fid = 1",
        "DELETE FROM zones WHERE fid = 2",
    ]
    rebuild(source, path, change=changes).close()
    found = measure(path, include=True)
    assert [row["name"] for row in found] == ["long" * 3000, None, "", "with \"quotes\",\n and lines"]
    assert [row["later"] for row in found] == ["it's new"] * 4
    # The type of the column decides, and not that SQLite stores whole numbers in fewer bytes.
    assert [repr(row["number"]) for row in found] == ["2.0", "-1.0", "-1.0", "-1.0"]
    path.unlink()

    # Changes that SQLite keeps in another file until everybody has closed this one.
    log = ["journal_mode = WAL", "wal_autocheckpoint = 0"]
    for name in ("other.gpkg", "CAPITAL.GPKG"):
        writer = rebuild(source, tmp_path / name, *log)
        writer.execute("PRAGMA wal_checkpoint(TRUNCATE)")
        writer.execute("UPDATE zones SET name = 'changed'")
        writer.execute("DELETE FROM zones WHERE fid = 5")
        writer.commit()
        writer.execute("UPDATE zones SET name = 'not yet'")
        assert (tmp_path / f"{name}-wal").stat().st_size > 0
        found = measure(tmp_path / name, include="name")
        assert [row["name"] for row in found] == ["changed"] * 4
        writer.close()


def test_numbers_that_do_not_fit_into_their_column(tmp_path):
    path = write(table(), tmp_path / "zones.gpkg", SPATIAL_INDEX="NO")
    db = sqlite3.connect(path)
    db.execute("UPDATE zones SET single = 1e300 WHERE fid = 1")
    db.commit()
    db.close()
    assert measure(path, include="single")[0]["single"] == 1e300


def test_what_only_other_programs_read(tmp_path):
    """What the engine does not know goes to GDAL, in its own copy or that of GeoPandas."""
    source = write(table(), tmp_path / "zones.gpkg")
    db = sqlite3.connect(source)
    db.execute("CREATE VIEW shown AS SELECT fid, geom, whole AS more FROM zones WHERE fid < 3")
    db.execute("INSERT INTO gpkg_contents (table_name, data_type, identifier, srs_id) VALUES ('shown', 'features', 'shown', 3857)")
    db.execute("INSERT INTO gpkg_geometry_columns VALUES ('shown', 'geom', 'GEOMETRY', 3857, 0, 0)")
    db.commit()
    db.close()
    found = measure(source, include="more", layer="shown")
    assert [row["more"] for row in found] == [1, -(2**31)]
    assert [row["count"] for row in found] == [row["count"] for row in measure(outlines()[:2])]


def test_compressed_geojson(tmp_path):
    frame = gpd.GeoDataFrame({"n": [1, 2]}, geometry=outlines()[:2], crs="EPSG:4326")
    for suffix in ("geojson", "geojsonl"):
        frame.to_file(tmp_path / f"zones.{suffix}", driver="GeoJSON" if suffix == "geojson" else "GeoJSONSeq")
        with open(tmp_path / f"zones.{suffix}", "rb") as file, gzip.open(tmp_path / f"zones.{suffix}.gz", "wb") as packed:
            shutil.copyfileobj(file, packed)
        found = measure(tmp_path / f"zones.{suffix}.gz", include=True, crs="EPSG:4326")
        assert found == measure(tmp_path / f"zones.{suffix}", include=True, crs="EPSG:4326")


def test_rows_that_share_their_bytes(tmp_path):
    """In a GeoPackage, a small page could otherwise stand for any number of rows with long texts."""
    many = pa.concat_tables([table().slice(0, 1)] * 200)
    path = write(many, tmp_path / "zones.gpkg")
    assert len(measure(path)) == 200
    db = sqlite3.connect(path)
    page, root = (db.execute(sql).fetchone()[0] for sql in (
        "PRAGMA page_size", "SELECT rootpage FROM sqlite_schema WHERE name = 'zones'"))
    db.close()
    content = bytearray(path.read_bytes())
    # The root says where the page with the last rows is.
    at = (root - 1) * page
    assert content[at] == 5
    at = (int.from_bytes(content[at + 8:at + 12], "big") - 1) * page
    assert content[at] == 13
    count = int.from_bytes(content[at + 3:at + 5], "big")
    content[at + 8:at + 8 + 2 * count] = content[at + 8:at + 10] * count
    path.write_bytes(content)
    if count > 1:
        assert measure(path)
    count = 500
    content[at + 3:at + 5] = count.to_bytes(2, "big")
    content[at + 8:at + 8 + 2 * count] = content[at + 8:at + 10] * count
    path.write_bytes(content)
    with pytest.raises(EngineError, match="the file is damaged: rows overlap on page"):
        measure(path)


def test_flatgeobuf_files_with_too_few_or_too_many_zones(tmp_path):
    path = write(table(), tmp_path / "zones.fgb")
    expected = measure(path, include=True)
    content = path.read_bytes()
    ends = [12 + int.from_bytes(content[8:12], "little")]
    while ends[-1] < len(content):
        ends.append(ends[-1] + 4 + int.from_bytes(content[ends[-1]:ends[-1] + 4], "little"))
    assert len(ends) == 6
    # GDAL does not look at what follows the last zone, either.
    for more in (b"\0", b"something else", content[ends[4]:]):
        path.write_bytes(content + more)
        assert measure(path, include=True) == expected
    path.write_bytes(content[:ends[4]])
    with pytest.raises(EngineError, match="the file ends too early: it has 4 of its 5 zones"):
        measure(path)


def test_zip_files_that_promise_too_much(tmp_path):
    """Whoever trusts their sizes takes that much memory, before anything is unpacked."""
    path = tmp_path / "zones.zip"
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as file:
        file.writestr("zones.geojson", json.dumps(shapely.geometry.mapping(box(1, 1, 2, 2))))
    assert len(measure(path, crs="EPSG:4326")) == 1
    content = bytearray(path.read_bytes())
    at = content.index(b"PK\x01\x02") + 24
    for size, message in ((1 << 20, "the ZIP file is damaged"), (0xf0000000, "it would take more than 1024 MiB")):
        content[at:at + 4] = size.to_bytes(4, "little")
        path.write_bytes(content)
        with pytest.raises(EngineError, match=message):
            measure(path)


def test_damaged_files(tmp_path):
    for suffix in SUFFIXES:
        path = write(table(), tmp_path / f"zones.{suffix}")
        content = path.read_bytes()
        path.write_bytes(content[:len(content) * 3 // 5])
        with pytest.raises(EngineError, match="cannot read zones from .*(too early|damaged|not possible|ends)"):
            measure(path)
        path.write_bytes(b"something else" * 100)
        with pytest.raises(EngineError, match="it is not a"):
            measure(path)
        with pytest.raises(FileNotFoundError):
            measure(tmp_path / f"nowhere.{suffix}")
    archive = tmp_path / "zones.zip"
    archive.write_bytes(b"something else" * 100)
    with pytest.raises(EngineError, match="it is not a ZIP file"):
        measure(archive)
    with zipfile.ZipFile(archive, "w") as file:
        file.writestr("zones.txt", "nothing")
    with pytest.raises((EngineError, pyogrio.errors.DataSourceError)):
        measure(archive)
