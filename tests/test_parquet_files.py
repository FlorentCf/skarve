"""Parquet files with zones: the engine reads them itself, with the same values as pyarrow."""

import datetime as dt
import decimal
import functools
import json
import random
import threading
import time
import warnings
import zipfile
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer

import geopandas as gpd
import numpy as np
import pyarrow as pa
import pyarrow.parquet as pq
import pytest
import shapely
from shapely.geometry import MultiPolygon, box

from skarve import EngineError, RequestError, zonal_stats
from skarve.zones import _read_own_file, read_zones

RASTER = np.arange(100, dtype="f4").reshape(10, 10)
# A pixel is 1 wide, and the raster covers 0 to 10 in both directions.
PLACE = {"transform": (0, 1, 0, 10, 0, -1)}
# More rows than are put together in one piece of work.
ROWS = 5000


@pytest.fixture(autouse=True)
def warnings_are_errors():
    with warnings.catch_warnings():
        warnings.simplefilter("error", UserWarning)
        yield


def measure(zones, **options):
    return zonal_stats(zones, RASTER, "count sum mean", **{"output": "records", **PLACE, **options})


def write(table, path, geo=None, **options):
    """Write a table. `geo` is what GeoParquet says about the column with the outlines."""
    if geo is not None:
        about = {"version": "1.1.0", "primary_column": "geometry", "columns": {"geometry": {"encoding": "WKB", **geo}}}
        table = table.replace_schema_metadata({"geo": json.dumps(about)})
    # On macOS, pyarrow may be unable to open files by name.
    with open(path, "wb") as file:
        pq.write_table(table, file, **options)
    return path


def own(path, include=True, form="wkb", threads=2):
    """The outlines and the values that the engine itself reads."""
    zones = _read_own_file(str(path), None, include, form, threads)
    return zones.wkb.to_pylist(), zones.columns, zones.crs


def outline(i):
    x, y = i % 8, i // 8 % 8
    zone = box(x, y, x + 1.5, y + 1.25)
    if i % 5 == 1:
        zone = zone.difference(box(x + 0.25, y + 0.25, x + 0.5, y + 0.75))
    if i % 5 == 2:
        zone = MultiPolygon([zone, box(9, 9, 9 + (i + 1) / 10000, 10)])
    return None if i % 5 == 3 else zone


def simple_columns(rows=ROWS):
    """Columns of which pyarrow and the engine give the same values. Something is missing in most of them."""
    source = random.Random(1)

    def some(make):
        return [None if source.random() < 0.2 else make(i) for i in range(rows)]

    texts = ["", "a", "Zürich", "日本", 'say "x"\n', "\\", "\u2028", "x" * 300]
    moment = dt.datetime(1969, 12, 31, 23, 59, 59)
    whole = {f"{sign}{bits}": some(lambda i: source.randrange(2**bits) - (2 ** (bits - 1) if sign == "int" else 0))
             for sign in ("int", "uint") for bits in (8, 16, 32, 64)}
    return {
        **{name: pa.array(values, name) for name, values in whole.items()},
        "row": pa.array(range(rows)),
        "double": pa.array(some(lambda i: source.choice([0.1, -0.0, 1e300, 5e-324, source.random()]))),
        "flag": pa.array(some(lambda i: source.random() < 0.5)),
        "yes": pa.array([True] * rows),
        "text": pa.array(some(lambda i: source.choice(texts) + str(i % 40))),
        "large": pa.array(some(lambda i: source.choice(texts)), pa.large_string()),
        "kind": pa.array(some(lambda i: source.choice(["wood", "water", "town"]))),
        "day": pa.array(some(lambda i: moment.date() + dt.timedelta(days=i * 13 - 9000))),
        "milli": pa.array(some(lambda i: moment + dt.timedelta(milliseconds=i * 7919)), pa.timestamp("ms")),
        "micro": pa.array(some(lambda i: moment - dt.timedelta(microseconds=i * 7919**2)), pa.timestamp("us", "UTC")),
        "nothing": pa.nulls(rows, pa.int32()),
    }


def nested_columns(rows=ROWS):
    source = random.Random(2)

    def maybe(value):
        return None if source.random() < 0.2 else value

    def some(make):
        return [maybe(make(i)) for i in range(rows)]

    def list_of(depth):
        return [maybe([maybe(f"t{k}") for k in range(j)]) for j in range(depth)]

    def name(i):
        return {"primary": maybe(f"n{i}"), "common": maybe({"en": maybe("E"), "rank": i})}

    def origins(i):
        return [maybe({"name": f"s{k}", "at": [k, None, i]}) for k in range(i % 4)]

    names = pa.struct([("primary", pa.string()), ("common", pa.struct([("en", pa.string()), ("rank", pa.int64())]))])
    sources = pa.list_(pa.struct([("name", pa.string()), ("at", pa.list_(pa.int64()))]))
    deep = pa.struct([("a", pa.list_(pa.struct([("b", pa.struct([("c", pa.list_(pa.int64()))]))])))])
    return {
        "list": pa.array(some(lambda i: [maybe(k) for k in range(i % 5)]), pa.list_(pa.int32())),
        "lists": pa.array(some(lambda i: list_of(i % 4)), pa.list_(pa.list_(pa.string()))),
        "names": pa.array(some(name), names),
        "sources": pa.array(some(origins), sources),
        "deep": pa.array(some(lambda i: {"a": [{"b": {"c": maybe([i, i])}}]}), deep),
    }


def table(columns, rows=ROWS):
    outlines = pa.array([None if (zone := outline(i)) is None else zone.wkb for i in range(rows)], pa.binary())
    return pa.table({"geometry": outlines, **columns})


WHOLE = [f"{sign}{bits}" for sign in ("int", "uint") for bits in (8, 16, 32, 64)] + ["row", "day", "milli", "micro"]
WAYS = {
    "as usual": {},
    "without codes": {"use_dictionary": False, "compression": "none"},
    "many small pages": {"data_page_size": 1000, "compression": "gzip", "row_group_size": 1700},
    "newer pages": {"data_page_version": "2.0", "data_page_size": 5000, "compression": "zstd"},
    "newer pages, not compressed": {"data_page_version": "2.0", "data_page_size": 5000, "compression": "none"},
    "LZ4": {"compression": "lz4", "write_page_checksum": True, "data_page_size": 10000},
    "too many codes": {"dictionary_pagesize_limit": 1000},
    "differences": {
        "use_dictionary": False,
        "column_encoding": {
            **{name: "DELTA_BINARY_PACKED" for name in WHOLE},
            "text": "DELTA_BYTE_ARRAY",
            "large": "DELTA_LENGTH_BYTE_ARRAY",
            "geometry": "DELTA_LENGTH_BYTE_ARRAY",
            "flag": "RLE",
            "yes": "RLE",
            "double": "BYTE_STREAM_SPLIT",
        },
    },
}


@pytest.mark.parametrize("way", WAYS)
def test_all_ways_to_store_values(tmp_path, way):
    simple = table(simple_columns())
    path = write(simple, tmp_path / "zones.parquet", geo={}, **WAYS[way])
    outlines, columns, crs = own(path)
    assert crs == "EPSG:4326"
    assert outlines == simple["geometry"].to_pylist()
    assert list(columns) == simple.column_names[1:]
    for name, values in columns.items():
        assert values == simple[name].to_pylist(), name
    if way == "differences":
        return
    nested = table(nested_columns())
    path = write(nested, path, geo={}, **WAYS[way])
    _, columns, _ = own(path, form="short")
    for name, values in columns.items():
        assert values == nested[name].to_pylist(), name


def test_other_types_of_values(tmp_path):
    """Those that JSON does not know."""
    day = dt.date(2024, 2, 29)
    price, whole = decimal.Decimal, pa.decimal256(60, 0)
    content = table({
        "half": pa.array(np.array([1.5, 0.1, -2, 0], np.float16)),
        "single": pa.array([0.1, 1e-20, None, 3e38], pa.float32()),
        "odd": pa.array([float("nan"), float("inf"), float("-inf"), 1.5]),
        "bytes": pa.array([b"\0\xff", b"", None, b"a"]),
        "fixed": pa.array([b"\0\xff", b"ab", None, b"cd"], pa.binary(2)),
        "small": pa.array([price("-1.50"), price("0.01"), None, price("12345.67")]),
        "large": pa.array([price(-(10**30)), None, price(7), price(0)], whole),
        "time": pa.array([dt.time(1, 2, 3), dt.time(4, 5, 6, 700_000), None, dt.time(23, 59, 59, 1)]),
        "nano": pa.array([1, 1_700_000_000_123_456_789, None, -1], pa.timestamp("ns")),
        "days": pa.array([day, dt.date(1, 1, 1), None, dt.date(9999, 12, 31)], pa.date64()),
        "map": pa.array([[("a", 1), ("b", None)], [], None, [("c", 3)]], pa.map_(pa.string(), pa.int32())),
        "numbers": pa.array([[(1, "a")], [], None, [(2, None), (3, "c")]], pa.map_(pa.int32(), pa.string())),
    }, 4)
    path = write(content, tmp_path / "zones.parquet", geo={})
    _, columns, _ = own(path)
    epoch = dt.datetime(1970, 1, 1)
    later = dt.datetime(2023, 11, 14, 22, 13, 20, 123456)
    assert columns == {
        # The shortest text of a number is the one that was meant.
        "half": [1.5, pytest.approx(0.1, abs=1e-4), -2, 0],
        "single": [0.1, 1e-20, None, 3e38],
        "odd": [None, None, None, 1.5],
        "bytes": ["00FF", "", None, "61"],
        "fixed": ["00FF", "6162", None, "6364"],
        "small": [-1.5, 0.01, None, 12345.67],
        "large": [-(10**30), None, 7, 0],
        "time": ["01:02:03", "04:05:06.700", None, "23:59:59.000001"],
        "nano": [epoch, later, None, epoch - dt.timedelta(microseconds=1)],
        "days": [day, dt.date(1, 1, 1), None, dt.date(9999, 12, 31)],
        "map": [{"a": 1, "b": None}, {}, None, {"c": 3}],
        "numbers": [{"1": "a"}, {}, None, {"2": None, "3": "c"}],
    }
    # Hadoop wrote times like this for a long time.
    path = write(content.select(["geometry", "nano"]), path, geo={}, use_deprecated_int96_timestamps=True)
    assert own(path)[1]["nano"] == columns["nano"]
    # With pyarrow, the columns keep their types.
    path = write(content, path, geo={})
    found = measure(path, include=["small", "large", "bytes", "time"], crs="EPSG:4326")
    assert [row["small"] for row in found] == content["small"].to_pylist()
    assert [row["bytes"] for row in found] == [b"\0\xff", b"", None, b"a"]
    assert found[0]["time"] == dt.time(1, 2, 3)
    arrow = measure(path, include=True, crs="EPSG:4326", output="arrow")
    assert arrow.schema.field("large").type == whole


def test_parts_of_columns(tmp_path):
    content = table(nested_columns(40), 40)
    path = write(content, tmp_path / "zones.parquet", geo={})
    found = measure(path, include=["names.primary", "names.common.rank", "list"], crs="EPSG:4326")
    names = content["names"].to_pylist()
    assert [row["names.primary"] for row in found] == [name and name["primary"] for name in names]
    assert [row["names.common.rank"] for row in found] == [
        name and name["common"] and name["common"]["rank"] for name in names]
    assert [row["list"] for row in found] == content["list"].to_pylist()
    with pytest.raises(RequestError, match="the zones have no column names.other; there are list, lists, names"):
        measure(path, include="names.other", crs="EPSG:4326")
    # They keep their types.
    day = dt.date(2024, 1, 1)
    about = pa.array([None if i % 3 else {"since": day, "price": decimal.Decimal(i)} for i in range(40)])
    dates = write(content.append_column("about", about), tmp_path / "dates.parquet", geo={})
    found = measure(dates, include=["about.since", "about.price", "names.primary"], crs="EPSG:4326")
    assert found[3]["about.since"] == day and found[3]["about.price"] == decimal.Decimal(3)
    assert found[4]["about.since"] is None
    # The name of a column can have a point itself, and then it means that.
    content = content.append_column("names.primary", pa.array(range(40)))
    path = write(content, path, geo={})
    found = measure(path, include=["names.primary"], crs="EPSG:4326")
    assert [row["names.primary"] for row in found] == list(range(40))


def frame():
    return gpd.GeoDataFrame({"n": range(200)}, geometry=[outline(i) for i in range(200)], crs="EPSG:32631")


@pytest.mark.parametrize("kind", ["Point", "LineString", "Polygon", "MultiPoint", "MultiLineString", "MultiPolygon"])
@pytest.mark.parametrize("heights", [False, True])
def test_outlines_as_lists_of_numbers(tmp_path, kind, heights):
    """GeoParquet can store outlines of one kind in this form, which others can search quickly."""
    make = {
        "Point": lambda zone: zone.centroid,
        "LineString": lambda zone: shapely.LineString(zone.geoms[0].exterior.coords),
        "Polygon": lambda zone: zone.geoms[0],
        "MultiPoint": lambda zone: shapely.MultiPoint(shapely.get_coordinates(zone)),
        "MultiLineString": lambda zone: shapely.MultiLineString([part.exterior.coords for part in zone.geoms]),
        "MultiPolygon": lambda zone: zone,
    }[kind]
    zones = [outline(i) for i in range(6000)]
    zones = [MultiPolygon([zone]) if isinstance(zone, shapely.Polygon) else zone for zone in zones]
    zones = [None if zone is None else make(zone) for zone in zones]
    if heights:
        zones = [None if zone is None else shapely.force_3d(zone, i) for i, zone in enumerate(zones)]
    if kind != "Point":
        zones[7] = type(zones[0])()
    source = gpd.GeoDataFrame({"n": range(6000)}, geometry=zones, crs="EPSG:32631")
    path = tmp_path / "zones.parquet"
    with open(path, "wb") as file:
        source.to_parquet(file, geometry_encoding="geoarrow", schema_version="1.1.0", row_group_size=5000)
    outlines, columns, crs = own(path)
    assert (crs, columns["n"]) == ("EPSG:32631", list(range(6000)))
    if kind != "Point":
        # The type of an empty one says that it could have heights.
        assert shapely.from_wkb(outlines[7]).is_empty
        zones[7], outlines[7] = None, None
    assert outlines == [None if zone is None else shapely.to_wkb(zone, flavor="iso") for zone in zones]
    if "Polygon" in kind:
        # Heights are not needed to measure them.
        assert measure(path, threads=1) == measure(source, threads=3)


def test_what_the_file_says_about_the_crs(tmp_path):
    content = table({"n": pa.array(range(5))}, 5)
    path = tmp_path / "zones.parquet"
    projjson = json.loads(frame().crs.to_json())
    for geo, expected in [
        ({}, "EPSG:4326"),
        ({"crs": None}, None),
        ({"crs": projjson}, "EPSG:32631"),
        # The first versions had WKT.
        ({"crs": frame().crs.to_wkt()}, "EPSG:32631"),
    ]:
        write(content, path, geo=geo)
        assert own(path)[2] == expected
        assert read_zones(path, None, ["n"]).crs == expected
    # Without that description, nothing is known.
    assert own(write(content, path))[2] is None
    local = {"crs": {"type": "EngineeringCRS", "name": "a town", "datum": {"name": "its church"}}}
    with pytest.warns(UserWarning, match='the zones name a CRS that is not known: {"datum"'):
        assert own(write(content, path, geo=local))[2] is None
    globe = {"crs": None, "edges": "spherical"}
    with pytest.warns(UserWarning, match="the edges of the zones are shortest ways on the globe"):
        assert own(write(content, path, geo=globe))[2] is None


def test_the_column_with_the_outlines(tmp_path):
    outlines = table({}, 5)["geometry"]
    path = tmp_path / "zones.parquet"
    other = pa.array([b"no outline"] * 5)
    for columns in (
        {"key": other, "geometry": outlines},
        {"key": other, "geom": outlines},
        {"n": pa.array(range(5)), "shape": outlines},
    ):
        found = own(write(pa.table(columns), path))
        assert found[0] == outlines.to_pylist()
        assert list(found[1]) == [name for name in columns if columns[name] is not outlines]
    with pytest.raises(RequestError, match="the table has no column with WKB, such as geometry"):
        measure(write(pa.table({"n": pa.array(range(5))}), path))
    with pytest.raises(RequestError, match="files of this format have no layers"):
        measure(path, layer="n")
    twice = pa.table([outlines, *[pa.array([k] * 5) for k in range(3)]], ["geometry", "a", "b", "a"])
    write(twice, path, geo={})
    assert measure(path, include="b", crs="EPSG:4326")[0]["b"] == 1
    for include in (True, "a"):
        with pytest.raises(RequestError, match="the zones have several columns with the name a"):
            measure(path, include=include, crs="EPSG:4326")
    # Boxes only say where to look for the zones.
    with open(path, "wb") as file:
        frame().to_parquet(file, write_covering_bbox=True, schema_version="1.1.0")
    assert list(own(path)[1]) == ["n"]
    for zones in (path, pq.read_table(open(path, "rb"))):
        assert list(measure(zones, include=True)[0]) == ["n", "count", "sum", "mean"]
        assert measure(zones, include="bbox")[0]["bbox"] == {"xmin": 0, "ymin": 0, "xmax": 1.5, "ymax": 1.25}


def test_types_of_outlines_of_newer_files(tmp_path):
    """Parquet itself has types for outlines since 2025, which name their CRS."""

    class Outlines(pa.ExtensionType):
        def __init__(self, about):
            self.about = about
            super().__init__(pa.binary(), "geoarrow.wkb")

        def __arrow_ext_serialize__(self):
            return json.dumps(self.about).encode()

        @classmethod
        def __arrow_ext_deserialize__(cls, storage_type, serialized):
            return cls(json.loads(serialized or b"{}"))

    outlines = table({}, 5)["geometry"].combine_chunks()
    path = tmp_path / "zones.parquet"
    pa.register_extension_type(Outlines({}))
    try:
        for about, expected in [
            ({}, None),
            ({"crs": "OGC:CRS84"}, "EPSG:4326"),
            ({"crs": "EPSG:32631"}, "EPSG:32631"),
            ({"crs": json.loads(frame().crs.to_json())}, "EPSG:32631"),
        ]:
            # The first column would be taken otherwise.
            content = pa.table({"key": pa.array([b"no outline"] * 5),
                                "shape": pa.ExtensionArray.from_storage(Outlines(about), outlines)})
            found, columns, crs = own(write(content, path, store_schema=False))
            assert (found, list(columns), crs) == (outlines.to_pylist(), ["key"], expected)
        globe = pa.ExtensionArray.from_storage(Outlines({"edges": "spherical"}), outlines)
        with pytest.warns(UserWarning, match="shortest ways on the globe"):
            own(write(pa.table({"shape": globe}), path, store_schema=False))
    finally:
        pa.unregister_extension_type("geoarrow.wkb")


def test_files_of_polars(tmp_path):
    polars = pytest.importorskip("polars")
    content = table({**simple_columns(), **nested_columns()})
    path = tmp_path / "zones.parquet"
    for options in ({}, {"row_group_size": 1500, "data_page_size": 3000, "compression": "lz4"}):
        polars.from_arrow(content).write_parquet(path, **options)
        outlines, columns, _ = own(path)
        assert outlines == content["geometry"].to_pylist()
        for name, values in columns.items():
            assert values == content[name].to_pylist(), name


def test_the_same_statistics_from_everywhere(tmp_path, serve):
    """A file on a computer, on a server and in a ZIP file, with one thread and with several."""
    zones = frame()
    path = tmp_path / "zones.parquet"
    with open(path, "wb") as file:
        zones.to_parquet(file, row_group_size=30)
    expected = measure(zones, include=True)
    with zipfile.ZipFile(tmp_path / "zones.zip", "w") as archive:
        archive.write(path, "a folder/ZONES.PARQUET")
    server = serve(tmp_path)
    for place in (path, str(path), tmp_path / "zones.zip", f"{server}/zones.parquet", f"{server}/zones.parquet?key=1"):
        for threads in (1, 3):
            assert measure(place, include=True, threads=threads) == expected
    empty = zones[:0]
    with open(path, "wb") as file:
        empty.to_parquet(file)
    assert measure(path, include=True) == []


def test_only_what_is_needed_comes_from_a_server(tmp_path, serve):
    noise = np.random.default_rng(3)
    columns = {name: pa.array(noise.random(ROWS)) for name in ("a", "b", "c")}
    columns["text"] = pa.array([str(value) * 20 for value in noise.random(ROWS)])
    content = table(columns)
    path = write(content, tmp_path / "zones.parquet", geo={}, row_group_size=1000, compression="none",
                 use_dictionary=False)
    asked = []
    server = serve(tmp_path, before=asked.append)
    outlines, found, _ = own(f"{server}/zones.parquet", include=["b"])
    assert outlines == content["geometry"].to_pylist()
    assert found["b"] == content["b"].to_pylist()
    with open(path, "rb") as file:
        about = pq.ParquetFile(file).metadata
        places = [about.row_group(group).column(column) for group in range(5) for column in (0, 2)]
    # The end, and two columns of each of the five groups.
    assert sorted(asked)[:-1] == sorted(place.data_page_offset for place in places)


def test_a_server_that_only_sends_whole_files(tmp_path):
    """Such as `python -m http.server`."""

    class Handler(SimpleHTTPRequestHandler):
        def log_message(self, *_):
            pass

    path = write(table(simple_columns()), tmp_path / "zones.parquet", geo={})
    with ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=tmp_path)) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        address = f"http://127.0.0.1:{server.server_port}"
        assert own(f"{address}/zones.parquet") == own(path)
        with pytest.raises(EngineError, match="cannot read zones from none.parquet: the server has no such file"):
            own(f"{address}/none.parquet")
        server.shutdown()


def test_what_only_other_programs_read(tmp_path):
    content = table({"n": pa.array(range(50))}, 50)
    path = write(content, tmp_path / "zones.parquet", geo={}, compression="brotli")
    try:
        # Some builds of GDAL have a driver for Parquet, such as the one of Homebrew.
        assert own(path)[1] == {"n": list(range(50))}
    except EngineError as error:
        assert "the column geometry: it is compressed with Brotli" in str(error)
    found = measure(path, include=True, crs="EPSG:4326")
    assert found == measure(content.replace_schema_metadata({"geo": json.dumps({
        "primary_column": "geometry", "columns": {"geometry": {"encoding": "WKB"}}})}), include=True)


def test_damaged_files(tmp_path):
    """They are errors or have other values, but neither take long nor stop the program."""
    source = random.Random(4)
    content = table({**simple_columns(30), **nested_columns(30)}, 30)
    path = tmp_path / "zones.parquet"
    whole = []
    for way in ("as usual", "newer pages", "LZ4", "differences"):
        columns = content.select(["geometry", *simple_columns(1)]) if way == "differences" else content
        whole.append(write(columns, path, geo={}, **WAYS[way]).read_bytes())
    start = time.monotonic()
    results = {"read": 0, "failed": 0}
    for number in range(400):
        data = bytearray(source.choice(whole))
        length = int.from_bytes(data[-8:-4], "little")
        for _ in range(source.choice([1, 1, 3, 20])):
            # The description at the end matters most.
            in_description = source.random() < 0.6
            at = len(data) - 8 - source.randrange(1, length) if in_description else source.randrange(len(data))
            data[at] = source.randrange(256)
        if number % 20 == 0:
            del data[source.randrange(len(data)):]
        path.write_bytes(data)
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            try:
                own(path, form=source.choice(["short", "wkb", "geojson"]))
                results["read"] += 1
            except EngineError as error:
                assert str(error).startswith(f"cannot read zones from {path}: ")
                results["failed"] += 1
    assert min(results.values()) > 20
    assert time.monotonic() - start < 60
    for text in (b"", b"PAR1", b"PAR1\0\0\0\0PAR1", b"PAR1\xff\xff\xff\x7fPAR1", b"PK\3\4 something else"):
        path.write_bytes(text)
        with pytest.raises(EngineError):
            own(path)
