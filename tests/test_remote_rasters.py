"""Rasters on servers that are busy, slow to answer, somewhere else, or only reached in a certain way."""

import os
import re
import shutil
import socket
import ssl
import subprocess
import sys
import threading
import time
from email.utils import formatdate
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from itertools import cycle, product
from pathlib import Path
from urllib.parse import urlsplit

import numpy as np
import pandas as pd
import pytest
import rasterio
import zarr
from affine import Affine
from shapely.geometry import box

from skarve import EngineError, Skarve, zonal_stats

CRS = "EPSG:32631"
SIZE = 1024
STATS = ["count", "mean", "median", "std", "majority"]
# Where the raster is divided into the files of a mosaic, in both directions.
CUT = 500
PARTS = [f"part_{row}_{column}.tif" for row in range(2) for column in range(2)]
RASTERS = ["dem.tif", "dem.skv", "dem.zarr", "shards.zarr", "mosaic"]


@pytest.fixture(scope="module")
def folder(tmp_path_factory):
    """The same pixels as `dem.tif`, `dem.skv`, `dem.zarr` and `shards.zarr`, and divided into `PARTS`."""
    folder = tmp_path_factory.mktemp("remote")
    values = np.random.default_rng(1).normal(500, 100, (SIZE, SIZE)).round().astype("f4")

    def write(name, rows, columns):
        part = values[rows, columns]
        transform = Affine(10, 0, 500_000 + 10 * columns.start, 0, -10, 6_000_000 - 10 * rows.start)
        options = {"driver": "GTiff", "count": 1, "dtype": "float32", "crs": CRS, "transform": transform}
        tiles = {"tiled": True, "blockxsize": 128, "blockysize": 128, "compress": "deflate"}
        with rasterio.open(folder / name, "w", height=part.shape[0], width=part.shape[1], **options, **tiles) as dataset:
            dataset.write(part, 1)

    halves = slice(0, CUT), slice(CUT, SIZE)
    write("dem.tif", slice(0, SIZE), slice(0, SIZE))
    for name, (rows, columns) in zip(PARTS, product(halves, halves)):
        write(name, rows, columns)
    engine = Skarve()
    with engine.infuse(str(folder / "dem.tif")) as source:
        engine.compile_source(str(folder / "dem.skv"), source=source.id)
    for name, shards in (("dem.zarr", None), ("shards.zarr", (512, 512))):
        array = zarr.create_array(folder / name, shape=values.shape, chunks=(128, 128), shards=shards, dtype="f4")
        array[:] = values
        array.attrs.update(transform=[10, 0, 500_000, 0, -10, 6_000_000], crs=CRS)
    return folder


ZONES = [box(500_000 + 990 * x, 5_990_000 + 980 * y, 500_950 + 990 * x, 5_990_970 + 980 * y) for x in range(10) for y in range(10)]
# Their pixels are not next to each other in a file.
SCATTERED = [box(500_900 + 2560 * x, 5_999_100 - 2560 * y, 501_000 + 2560 * x, 5_999_200 - 2560 * y) for x in range(4) for y in range(4)]


def asks_for_pixels(request):
    """Whether a request is for pixels, and not for what a file says about them."""
    part = re.fullmatch(r"bytes=(\d*)-\d+", request.headers.get("Range", ""))
    if "/c/" in request.path:
        # A chunk of a Zarr array is a file. A shard has several, and says at its end where they are.
        return not part or part[1] != ""
    # The others have everything else at the beginning.
    return bool(part and part[1]) and int(part[1]) > 24_000


class Server:
    """Serves the files of a folder. `trouble` says what goes wrong with a request, if anything.

    It gets the handler of the request and returns "busy", "forbidden", "cut off", "no answer",
    "answered" if it has done that itself, or `None`. Each answer takes `delay` seconds, `most` is
    how many requests were waiting at the same time, and `sent` how many bytes of files it has sent.
    Requests for pixels are not answered before a `crowd` of them is here, however slow the client is.
    `ranges` says which parts of a file it can send: "all", "none", or "known" for those whose first
    byte the client knows.
    """

    def __init__(self, folder, trouble=lambda request: None, identity="etag", has_head=True, ranges="all", context=None):
        self.requests, lock = [], threading.Condition()
        self.delay = self.waiting = self.most = self.sent = self.crowd = self.crowded = 0

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"
            disable_nagle_algorithm = True

            def do_GET(self):
                # A proxy gets the whole address.
                name = urlsplit(self.path).path.lstrip("/")
                path = folder / name
                with lock:
                    server.requests.append((self.command, name, {name.lower(): value for name, value in self.headers.items()}))
                    problem = trouble(self)
                    server.waiting += 1
                    server.most = max(server.most, server.waiting)
                    if server.crowd and asks_for_pixels(self):
                        server.crowded += 1
                        lock.notify_all()
                        lock.wait_for(lambda: server.crowded >= server.crowd, timeout=20)
                time.sleep(server.delay)
                with lock:
                    server.waiting -= 1
                if problem == "answered":
                    pass
                elif problem == "no answer":
                    self.connection.shutdown(socket.SHUT_RDWR)
                elif problem == "busy":
                    self.answer(503, {"Retry-After": "0"})
                elif problem == "forbidden":
                    self.answer(403)
                elif not path.is_file():
                    self.answer(404)
                elif self.command == "HEAD" and not has_head:
                    self.answer(405)
                else:
                    self.send(path, problem)

            do_HEAD = do_GET

            def send(self, path, problem):
                length, time_changed = path.stat().st_size, path.stat().st_mtime
                known = {"all": r"bytes=(\d*)-(\d+)", "known": r"bytes=(\d+)-(\d+)", "none": "nothing"}[ranges]
                part, first, last = re.fullmatch(known, self.headers.get("Range", "")), 0, length - 1
                if part and part[1]:
                    first, last = int(part[1]), min(int(part[2]), last)
                elif part:
                    first = max(length - int(part[2]), 0)
                headers = {"Content-Range": f"bytes {first}-{last}/{length}"} if part else {}
                if identity in ("etag", "weak"):
                    headers["ETag"] = f'{"W/" * (identity == "weak")}"{time_changed}"'
                if identity in ("weak", "time"):
                    headers["Last-Modified"] = formatdate(time_changed, usegmt=True)
                with path.open("rb") as file:
                    file.seek(first)
                    body = file.read(last + 1 - first)
                self.answer(206 if part else 200, headers, body, len(body) // 2 if problem == "cut off" else len(body))

            def answer(self, status, headers=(), body=b"", sent=0):
                self.send_response(status)
                for name, value in {"Content-Length": len(body), **dict(headers)}.items():
                    self.send_header(name, str(value))
                self.end_headers()
                if self.command == "GET":
                    self.wfile.write(body[:sent])
                    with lock:
                        server.sent += sent
                if sent < len(body):
                    self.connection.shutdown(socket.SHUT_RDWR)

            def log_message(self, *_):
                pass

        class _HTTPServer(ThreadingHTTPServer):
            # Python's default listen backlog of 5 makes macOS drop simultaneous SYNs when 16
            # concurrent workers open connections in the same burst.
            request_queue_size = 128
            daemon_threads = True

        server, self.http = self, _HTTPServer(("127.0.0.1", 0), Handler)
        self.http.handle_error = lambda *_: None  # of clients that leave
        if context:
            self.http.socket = context.wrap_socket(self.http.socket, server_side=True)
        self.port = self.http.server_port
        self.url = f"http://127.0.0.1:{self.port}"

    def __enter__(self):
        threading.Thread(target=self.http.serve_forever, daemon=True).start()
        return self

    def __exit__(self, *_):
        self.http.shutdown()
        self.http.server_close()


def spec(server, name, **http):
    options = {"http": {"allow_http": True, **http}}
    if name == "mosaic":
        return {"format": "mosaic", "locations": [f"{server.url}/{part}" for part in PARTS], **options}
    kind = {".tif": {}, ".skv": {"format": "skv"}, ".zarr": {"format": "zarr"}}[Path(name).suffix]
    return {"location": f"{server.url}/{name}", **kind, **options}


def test_remote_zarr_validates_the_coordinates_within_the_request_budget(tmp_path):
    import xarray as xr

    n = 16
    centers = np.arange(n) + 0.5
    data = xr.DataArray(np.ones((n, n), dtype="f4"), dims=("y", "x"), name="dem",
                        coords={"x": centers, "y": n - centers},
                        attrs={"GeoTransform": f"0 1 0 {n} 0 -1", "crs": CRS})
    data.to_dataset().to_zarr(tmp_path / "labels.zarr", zarr_format=2, consolidated=True,
                              encoding={name: {"chunks": (2,)} for name in ("x", "y")})
    with Server(tmp_path) as server, Skarve() as engine:
        def raster(budget):
            return dict(spec(server, "labels.zarr", max_requests=budget, max_concurrency=2), variable="dem")

        with pytest.raises(EngineError, match="request budget"):
            engine.infuse(raster(10))
        assert len(server.requests) <= 10
        server.requests.clear()
        with engine.infuse(raster(32)):
            paths = [path for _, path, _ in server.requests]
            for name in ("x", "y"):
                for chunk in range(n // 2):
                    assert paths.count(f"labels.zarr/{name}/{chunk}") == 1
            assert not any(path.startswith("labels.zarr/dem/") for path in paths)


@pytest.mark.parametrize(
    # Pixels that are next to each other in a file are downloaded with one request.
    "name, least",
    [("dem.tif", 8), ("dem.skv", 1), ("dem.zarr", 8), ("shards.zarr", 8), ("mosaic", len(PARTS))],
)
def test_many_parts_at_the_same_time(name, least, folder):
    with Server(folder) as server:
        server.delay = 0.05
        # What is needed soon stays here, whatever the size of the cache.
        small = {"cache_bytes": 1 << 17}
        for zones, http, least, most in ((SCATTERED, {}, least, 16), (SCATTERED, {"max_concurrency": 1}, 1, 1), (ZONES, small, 1, 16)):
            server.requests.clear()
            server.most = server.sent = server.crowded = 0
            server.crowd = least
            found = zonal_stats(zones, spec(server, name, **http), STATS)
            pd.testing.assert_frame_equal(found, zonal_stats(zones, str(folder / "dem.tif"), STATS), check_exact=True)
            assert least <= server.most <= most
            # Nothing is downloaded twice, except the initial metadata prefetch window (FIRST_BYTES = 64 KiB)
            # when the first tile crossing byte 65536 starts inside it.
            files = {folder / path for _, path, _ in server.requests}
            files = [file for file in files if file.is_file()]
            assert server.sent <= sum(file.stat().st_size for file in files) + len(files) * (1 << 16)


@pytest.mark.parametrize(
    "name, most",
    # The beginning of the file, the pixels, and a last look whether the file is still the same. SKV files and
    # shards have a directory, and nobody knows what is in the folder of a Zarr array.
    [("dem.tif", 3), ("dem.skv", 5), ("dem.zarr", 5), ("shards.zarr", 6), ("mosaic", 9)],
)
def test_few_requests_for_one_zone(name, most, folder):
    zone = [box(500_100, 5_998_900, 500_900, 5_999_900)]
    expected = zonal_stats(zone, str(folder / "dem.tif"), STATS)
    with Server(folder) as server:
        pd.testing.assert_frame_equal(zonal_stats(zone, spec(server, name), STATS), expected, check_exact=True)
        assert len(server.requests) <= most, [(command, path, headers.get("range")) for command, path, headers in server.requests]


@pytest.mark.parametrize("layout", ["pixel", "band"])
def test_carve_fits_downloads_to_the_cache_and_skips_decoded_tiles(tmp_path, layout):
    n = 512
    name = "small-blocks.tif"
    values = np.arange(n * n, dtype="f4").reshape(n, n)
    with rasterio.open(
        tmp_path / name, "w", driver="GTiff", width=n, height=n, count=2,
        dtype="float32", crs=CRS, transform=Affine(10, 0, 500_000, 0, -10, 6_000_000),
        tiled=True, blockxsize=32, blockysize=32, interleave=layout,
    ) as dst:
        dst.write(values, 1)
        dst.write(np.full_like(values, 2), 2)

    zone = box(500_000, 6_000_000 - 10 * n, 500_000 + 10 * n, 6_000_000).__geo_interface__
    query = dict(bands=[0], weight_band=1, metrics=["sum", "weighted_sum"])
    with Server(tmp_path) as server, Skarve() as engine:
        # 2 MiB of data, much more than fits in the download cache. There
        # are 256 tiles. Fetching each separately would exhaust the budget.
        source = spec(server, name, cache_bytes=1 << 17, max_requests=96, max_concurrency=4)
        with engine.infuse(source) as src:
            first = src.carve(zone, **query)
            assert first["bands"][0]["weighted_sum"] == 2 * values.sum(dtype="f8")
            mark = len(server.requests)
            second = src.carve(zone, **query)
            assert second["bands"] == first["bands"]
            # The decoded cache can hold all tiles. Check the version again
            # without downloading pixels we already have.
            assert [method for method, _, _ in server.requests[mark:]] == ["HEAD", "HEAD"]
            stamp = (tmp_path / name).stat().st_mtime + 2
            os.utime(tmp_path / name, (stamp, stamp))
            with pytest.raises(EngineError, match="the remote source changed"):
                src.carve(zone, **query)


def test_carve_groups_indexed_zarr_shard_requests(folder, tmp_path):
    full = box(500_000, 5_989_760, 510_240, 6_000_000).__geo_interface__
    expected_sum = zonal_stats([box(500_000, 5_989_760, 510_240, 6_000_000)], str(folder / "dem.tif"), "sum")["sum"][0]
    with Server(folder) as server, Skarve() as engine:
        # Four shards containing 64 inner chunks: shard indexes + coalesced shard ranges + version HEADs fit in <=14 requests.
        with engine.infuse(spec(server, "shards.zarr", max_requests=14, max_concurrency=4)) as src:
            mark = len(server.requests)
            first = src.carve(full, metrics=["sum"])
            assert first["bands"][0]["fractional_sum"] == expected_sum
            gets = [path for method, path, _ in server.requests[mark:] if method == "GET"]
            assert len(gets) <= 8, gets
            mark = len(server.requests)
            second = src.carve(full, metrics=["sum"])
            assert second["bands"] == first["bands"]
            assert [method for method, _, _ in server.requests[mark:]] == ["HEAD", "HEAD"]

    # Weighted 3D sharded Zarr with bounded cache_bytes, max_range_bytes, coalesce_gap_bytes, and shard/root mutation checks.
    n = 256
    values = np.arange(n * n, dtype="f4").reshape(n, n)
    data = np.stack([values, np.full_like(values, 2.0)], axis=0)
    weighted_store = tmp_path / "weighted_shards.zarr"
    arr = zarr.create_array(weighted_store, shape=data.shape, chunks=(1, 32, 32), shards=(1, 128, 128), dtype="f4")
    arr[:] = data
    arr.attrs.update(transform=[10, 0, 500_000, 0, -10, 6_000_000], crs=CRS)
    zone = box(500_000, 6_000_000 - 10 * n, 500_000 + 10 * n, 6_000_000).__geo_interface__
    query = dict(bands=[0], weight_band=1, metrics=["sum", "weighted_sum"])
    with Server(tmp_path) as server, Skarve() as engine:
        source = spec(
            server,
            "weighted_shards.zarr",
            cache_bytes=1 << 16,
            max_range_bytes=1 << 15,
            coalesce_gap_bytes=1024,
            max_requests=40,
            max_concurrency=4,
        )
        with engine.infuse(source) as src:
            first = src.carve(zone, **query)
            assert first["bands"][0]["weighted_sum"] == 2 * values.sum(dtype="f8")
            mark = len(server.requests)
            second = src.carve(zone, **query)
            assert second["bands"] == first["bands"]
            assert [method for method, _, _ in server.requests[mark:]] == ["HEAD", "HEAD"]
            zarr_json = weighted_store / "zarr.json"
            stamp = zarr_json.stat().st_mtime + 2
            os.utime(zarr_json, (stamp, stamp))
            with pytest.raises(EngineError, match="the remote source changed"):
                src.carve(zone, **query)



@pytest.mark.parametrize("name", RASTERS)
def test_a_part_that_is_refused_ends_a_query(name, folder):
    with Server(folder, lambda request: "forbidden" if asks_for_pixels(request) else None) as server:
        server.delay = 0.05
        with pytest.raises(EngineError, match="HTTP 403"):
            zonal_stats(SCATTERED, spec(server, name), STATS)
        # Those that were on the way when the first one failed.
        assert len(server.requests) <= 2 * len(PARTS) + 16


def test_a_file_whose_name_does_not_say_what_it_is(folder, tmp_path):
    for number, name in enumerate(["dem.tif", "dem.skv"]):
        shutil.copy(folder / name, tmp_path / str(number))
    with Server(tmp_path) as server:
        for number in range(2):
            found = zonal_stats(ZONES, f"{server.url}/{number}?key=value", STATS)
            pd.testing.assert_frame_equal(found, zonal_stats(ZONES, str(folder / "dem.tif"), STATS), check_exact=True)


@pytest.mark.parametrize("name", RASTERS)
def test_trouble_changes_nothing(name, folder):
    expected = zonal_stats(ZONES, str(folder / "dem.tif"), STATS)
    seen, problems = {}, cycle(["busy", "cut off", None, "no answer"])

    def trouble(request):
        # Nothing fails twice in the same way, and not everything fails, or it would take long.
        key = (request.command, request.path, request.headers.get("Range"))
        if key in seen or len(seen) == 12:
            return None
        seen[key] = next(problems)
        return seen[key]

    with Server(folder, trouble) as server:
        found = zonal_stats(ZONES, spec(server, name), STATS)
    pd.testing.assert_frame_equal(found, expected, check_exact=True)
    assert {"busy", "cut off", "no answer"} <= set(seen.values()), "that did not test anything"


def test_the_numbers_of_a_source_tell_about_tries(folder):
    problems = iter(["busy", None, "cut off"])
    with Server(folder, lambda request: next(problems, None) if request.command == "GET" else None) as server:
        with Skarve().infuse(spec(server, "dem.tif")) as source:
            value = source.carve(ZONES[0], metrics=["mean"])["bands"][0]["coverage_weighted_mean"]
            remote = source.inspect()["diagnostics"]["remote"]
        assert value == zonal_stats(ZONES[:1], str(folder / "dem.tif"), "mean")["mean"][0]
        assert (remote["retries"], remote["failed_requests"]) == (2, 2)
        assert remote["requests"] == len(server.requests)

        # Whoever wants to know at once can do without.
        problems = iter(["busy"] * 2)
        with pytest.raises(EngineError, match=r"cannot answer now \(HTTP 503 Service Unavailable\)$"):
            Skarve().infuse(spec(server, "dem.tif", retries=0))


@pytest.mark.parametrize("name", RASTERS)
def test_limits_are_for_a_query_and_not_for_the_life_of_a_source(name, folder):
    limits = {"max_requests": 12, "max_download_bytes": 1 << 18, "max_range_bytes": 1 << 17, "cache_bytes": 1 << 16}
    with Server(folder) as server, Skarve() as engine:
        with engine.infuse(spec(server, name, **limits)) as source:
            for zone in SCATTERED:
                found = source.carve(zone, metrics=["mean"])["bands"][0]["coverage_weighted_mean"]
                assert found == zonal_stats([zone], str(folder / "dem.tif"), "mean")["mean"][0]
            # They are for each file of a mosaic.
            for file in PARTS if name == "mosaic" else [name]:
                assert sum(path.startswith(file) for _, path, _ in server.requests) > limits["max_requests"]
        with engine.infuse(spec(server, name, **limits)) as source:
            with pytest.raises(EngineError, match="exhausted: `http.max_.*` allows"):
                source.carve(box(500_000, 5_989_760, 510_240, 6_000_000), metrics=["median"])


@pytest.mark.parametrize("identity", ["weak", "time"])
def test_a_server_without_strong_etags(identity, folder):
    raster, expected = str(folder / "dem.tif"), zonal_stats(ZONES, str(folder / "dem.tif"), STATS)
    with Server(folder, identity=identity) as server:
        pd.testing.assert_frame_equal(zonal_stats(ZONES, f"{server.url}/dem.tif", STATS), expected)
        pd.testing.assert_frame_equal(zonal_stats(ZONES, spec(server, "dem.zarr"), STATS), expected)
        with pytest.raises(EngineError, match="no strong ETag"):
            Skarve().infuse(spec(server, "dem.tif"))
        with Skarve().infuse(spec(server, "dem.tif", require_strong_etag=False)) as source:
            source.carve(ZONES[0])
            changed = os.stat(raster).st_mtime
            os.utime(raster, (changed + 1, changed + 1))
            with pytest.raises(EngineError, match="the remote source changed"):
                source.carve(ZONES[0])


def test_arrays_with_the_same_metadata_are_different(folder, tmp_path):
    # Many servers make the ETag from the content of a file.
    for name in ("a.zarr", "b.zarr"):
        shutil.copytree(folder / "dem.zarr", tmp_path / name)
        os.utime(tmp_path / name / "zarr.json", (1, 1))
    ids = []
    with Server(tmp_path) as server:
        for name in ("a.zarr", "b.zarr", "a.zarr"):
            with Skarve().infuse(spec(server, name)) as source:
                ids.append(source.metadata["metadata"]["source_id"])
    assert ids[0] == ids[2] != ids[1]


def test_a_server_that_only_answers_whole_requests(folder):
    expected = zonal_stats(ZONES, str(folder / "dem.tif"), STATS)
    with Server(folder, has_head=False) as server:
        for name in ("dem.tif", "shards.zarr"):
            pd.testing.assert_frame_equal(zonal_stats(ZONES, spec(server, name), STATS), expected)


def test_a_server_that_needs_the_first_byte_of_a_part(folder):
    # The directory of a shard is at its end.
    with Server(folder, ranges="known") as server:
        found = zonal_stats(ZONES, spec(server, "shards.zarr"), STATS)
        pd.testing.assert_frame_equal(found, zonal_stats(ZONES, str(folder / "dem.tif"), STATS), check_exact=True)
        from_the_end = [headers["range"] for *_, headers in server.requests if "=-" in headers.get("range", "")]
        assert 1 <= len(from_the_end) <= 4, "some at the same time, and none after that"


def test_a_server_that_only_sends_whole_files(folder):
    with Server(folder, ranges="none") as server:
        with pytest.raises(EngineError, match="download the file first"):
            Skarve().infuse(spec(server, "dem.tif"))
        # The chunks of a Zarr array are whole files anyway.
        found = zonal_stats(ZONES, spec(server, "dem.zarr"), STATS)
        pd.testing.assert_frame_equal(found, zonal_stats(ZONES, str(folder / "dem.zarr"), STATS))


def test_a_file_that_is_somewhere_else(folder):
    expected = zonal_stats(ZONES, str(folder / "dem.tif"), STATS)
    with Server(folder) as there:
        def to_there(request):
            request.answer(302, {"Location": f"{there.url}{request.path}"})
            return "answered"

        with Server(folder, to_there) as here:
            with pytest.raises(EngineError, match=r"`http.redirects` allows to go there"):
                Skarve().infuse(spec(here, "dem.tif"))
            http = {"headers": {"Authorization": "secret"}, "max_range_bytes": 1 << 16}
            found = zonal_stats(ZONES, spec(here, "dem.tif", **http), STATS)
            pd.testing.assert_frame_equal(found, expected)
            assert all(headers["authorization"] == "secret" for _, _, headers in here.requests[1:])
            assert all("authorization" not in headers for _, _, headers in there.requests)
            assert len(here.requests) == 3 and len(there.requests) > 20, "the place is remembered"


def test_an_address_without_a_server_or_a_file(folder):
    started = time.monotonic()
    with Server(folder) as server:
        with pytest.raises(EngineError, match=r"no such file \(HTTP 404\)"):
            zonal_stats(ZONES, f"{server.url}/other.tif")
    with socket.create_server(("127.0.0.1", 0)) as unused:
        port = unused.getsockname()[1]
    with pytest.raises(EngineError, match="no connection to the server"):
        zonal_stats(ZONES, f"http://127.0.0.1:{port}/dem.tif")
    assert time.monotonic() - started < 30


CERTIFICATES = """
[req]
distinguished_name = name
x509_extensions = authority
prompt = no
[name]
CN = Skarve test
[authority]
basicConstraints = critical, CA:TRUE
keyUsage = critical, keyCertSign
subjectKeyIdentifier = hash
[server]
basicConstraints = critical, CA:FALSE
subjectAltName = DNS:raster.invalid
"""


@pytest.fixture(scope="module")
def certificates(tmp_path_factory):
    """An authority that no computer knows, and a certificate from it for the server `raster.invalid`."""
    if not shutil.which("openssl"):
        pytest.skip("needs openssl to make certificates")
    folder = tmp_path_factory.mktemp("certificates")
    (folder / "config").write_text(CERTIFICATES)
    new = ["req", "-newkey", "rsa:2048", "-nodes", "-config", "config"]
    for command in (
        [*new, "-x509", "-days", "2", "-keyout", "authority.key", "-out", "authority.pem"],
        [*new, "-keyout", "server.key", "-out", "server.csr"],
        ["x509", "-req", "-days", "2", "-in", "server.csr", "-CA", "authority.pem", "-CAkey", "authority.key",
         "-CAcreateserial", "-extfile", "config", "-extensions", "server", "-out", "server.pem"],
    ):
        subprocess.run(["openssl", *command], cwd=folder, check=True, capture_output=True)
    return folder


class Proxy:
    """Takes all connections to one place, wherever they want to go. It remembers where."""

    def __init__(self, port):
        self.port_there, self.wanted = port, []
        self.socket = socket.create_server(("127.0.0.1", 0))
        self.url = f"http://127.0.0.1:{self.socket.getsockname()[1]}"
        threading.Thread(target=self.run, daemon=True).start()

    def run(self):
        while True:
            try:
                threading.Thread(target=self.serve, args=(self.socket.accept()[0],), daemon=True).start()
            except OSError:
                return

    def serve(self, client):
        request = b""
        while not request.endswith(b"\r\n\r\n"):
            request += client.recv(1)
        self.wanted.append(request.split(b"\r\n")[0].decode())
        client.sendall(b"HTTP/1.1 200 Connection established\r\n\r\n")
        server = socket.create_connection(("127.0.0.1", self.port_there))
        threading.Thread(target=self.copy, args=(server, client), daemon=True).start()
        self.copy(client, server)

    @staticmethod
    def copy(source, target):
        try:
            while data := source.recv(65536):
                target.sendall(data)
            target.shutdown(socket.SHUT_WR)
        except OSError:
            pass


def mean_in_another_process(location, **settings):
    """What the first zone gets there, with some environment variables. They count when a process first uses a server."""
    code = f"from skarve import zonal_stats; print(zonal_stats([{ZONES[0].wkb!r}], {location!r}, 'mean', output='records')[0]['mean'])"
    names = ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY", "SSL_CERT_FILE", "SSL_CERT_DIR", "CURL_CA_BUNDLE", "REQUESTS_CA_BUNDLE"]
    env = {name: value for name, value in os.environ.items() if name.upper() not in names}
    env["PYTHONPATH"] = os.pathsep.join(filter(None, sys.path))
    run = subprocess.run([sys.executable, "-c", code], env={**env, **settings}, capture_output=True, text=True, timeout=120)
    return run.stdout.strip() or run.stderr.strip().splitlines()[-1]


def test_a_proxy_and_an_authority_of_a_company(folder, certificates):
    expected = str(zonal_stats(ZONES[:1], str(folder / "dem.tif"), "mean")["mean"][0])
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(certificates / "server.pem", certificates / "server.key")
    authority, location = str(certificates / "authority.pem"), "https://raster.invalid/dem.tif"
    with Server(folder, context=context) as server:
        proxy = Proxy(server.port)
        for name in ("SSL_CERT_FILE", "CURL_CA_BUNDLE", "REQUESTS_CA_BUNDLE"):
            assert mean_in_another_process(location, HTTPS_PROXY=proxy.url, **{name: authority}) == expected
        assert set(proxy.wanted) == {"CONNECT raster.invalid:443 HTTP/1.1"}
        asked = len(server.requests)
        text = mean_in_another_process(location, HTTPS_PROXY=proxy.url)
        assert "the certificate of the server is not trusted" in text and "SSL_CERT_FILE" in text
        assert len(server.requests) == asked
        text = mean_in_another_process(location, HTTPS_PROXY=proxy.url, NO_PROXY="raster.invalid", SSL_CERT_FILE=authority)
        assert "no connection to the server" in text


def test_a_proxy_without_encryption(folder):
    expected = str(zonal_stats(ZONES[:1], str(folder / "dem.tif"), "mean")["mean"][0])
    with Server(folder) as server:
        # A proxy that is asked for http://… sends the request itself. Here it has the files.
        assert mean_in_another_process("http://raster.invalid/dem.tif", http_proxy=server.url) == expected
        assert {headers["host"] for _, _, headers in server.requests} == {"raster.invalid"}
        # No proxy can reach this computer by its own name.
        assert mean_in_another_process(f"{server.url}/dem.tif", http_proxy="http://127.0.0.1:9") == expected


def test_band_planar_coalescing_avoids_duplicate_bytes_and_excess_gets(tmp_path):
    from shapely.geometry import Point, Polygon

    def range_stats(server):
        gets = []
        for cmd, _, hdrs in server.requests:
            if cmd == "GET" and "range" in hdrs:
                m = re.fullmatch(r"bytes=(\d+)-(\d+)", hdrs["range"])
                if m:
                    gets.append((int(m.group(1)), int(m.group(2)) + 1))
        union = []
        for a, b in sorted(gets):
            if union and a <= union[-1][1]:
                union[-1][1] = max(union[-1][1], b)
            else:
                union.append([a, b])
        total = sum(b - a for a, b in gets)
        uniq = sum(b - a for a, b in union)
        return len(gets), total - uniq

    rng = np.random.default_rng(7)
    tr = Affine(30, 0, 500_000, 0, -30, 6_000_000)

    # 1. 4-band 32x32 band-planar GeoTIFF with coalesce_gap_bytes=256 KiB across one and multiple zones.
    frag = tmp_path / "frag.tif"
    data4 = rng.integers(100, 4000, (4, 1024, 1024), dtype="uint16")
    with rasterio.open(
        frag, "w", driver="GTiff", width=1024, height=1024, count=4,
        crs=CRS, transform=tr, dtype="uint16", tiled=True,
        blockxsize=32, blockysize=32, compress="deflate", predictor=2, interleave="band",
    ) as dst:
        dst.write(data4)
    patch = Polygon([
        (500_000 + 30 * px, 6_000_000 - 30 * py) for px, py in [
            (91.2, 403.7), (453.3, 91.25), (879.9, 859.4),
            (800.5, 960.3), (416.7, 895.7), (273.7, 950.7),
        ]
    ])
    sub_zones = [
        box(503_000 + 3500 * ix, 5_973_000 + 3500 * iy, 505_800 + 3500 * ix, 5_975_800 + 3500 * iy)
        for ix in range(4) for iy in range(4)
    ]

    # 2. 20-band 256x256 band-planar GeoTIFF without gap coalescing.
    stress = tmp_path / "stress.tif"
    data20 = rng.integers(100, 9000, (20, 2048, 2048), dtype="uint16")
    with rasterio.open(
        stress, "w", driver="GTiff", width=2048, height=2048, count=20,
        crs=CRS, transform=tr, dtype="uint16", tiled=True,
        blockxsize=256, blockysize=256, compress="deflate", predictor=2, interleave="band",
    ) as dst:
        dst.write(data20)
    circle = Point(500_000 + 30 * 1050.5, 6_000_000 - 30 * 1010.25).buffer(14_000, quad_segs=64)

    table_http = dict(
        allow_http=True, max_requests=4096, max_download_bytes=128 << 20, timeout_seconds=30,
        max_concurrency=16, max_range_bytes=8 << 20, cache_bytes=16 << 20,
        metadata_prefetch_bytes=65536, fused_open=True, redirects=5, require_strong_etag=False,
    )
    gap256_http = dict(table_http, coalesce_gap_bytes=256 << 10)

    expected_frag = zonal_stats([patch], str(frag), ["sum"], output="records")
    expected_subs = zonal_stats(sub_zones, str(frag), ["sum"], output="records")
    expected_stress = zonal_stats([circle], str(stress), ["sum"], output="records")

    with Server(tmp_path) as srv:
        # Single-polygon and 16-zone queries with 256 KiB gap coalescing must not re-download overlapping ranges.
        frag_gap_spec = dict(location=f"{srv.url}/frag.tif", http=gap256_http)
        srv.requests.clear()
        got_frag = zonal_stats([patch], frag_gap_spec, ["sum"], output="records", threads=1)
        assert got_frag == expected_frag
        gets_gap, dup_gap = range_stats(srv)
        assert dup_gap == 0
        assert gets_gap <= 24

        srv.requests.clear()
        got_subs = zonal_stats(sub_zones, frag_gap_spec, ["sum"], output="records", threads=2)
        assert got_subs == expected_subs
        _, dup_subs = range_stats(srv)
        assert dup_subs == 0

        # 20-band band-planar table query must coalesce adjacent spatial tiles within each band like carve.
        stress_spec = dict(location=f"{srv.url}/stress.tif", http=table_http)
        srv.requests.clear()
        with Skarve() as sk, sk.infuse(stress_spec) as r:
            carve_res = r.carve(circle, crs=CRS, metrics=["sum"])
        carve_gets, carve_dup = range_stats(srv)
        assert carve_dup == 0

        srv.requests.clear()
        got_stress = zonal_stats([circle], stress_spec, ["sum"], output="records", threads=1)
        assert got_stress == expected_stress
        assert [got_stress[0][f"band_{i + 1}_sum"] for i in range(20)] == [
            b["fractional_sum"] for b in carve_res["bands"]
        ]
        zonal_gets, zonal_dup = range_stats(srv)
        assert zonal_dup == 0
        assert zonal_gets <= carve_gets + 4

