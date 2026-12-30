"""Portable end-to-end tests for SKHD v1 remote metadata header caches (0-RTT cold open)."""
from __future__ import annotations

import http.server
import socketserver
import struct
import threading
from pathlib import Path

import numpy as np
import pytest

import skarve
from skarve.engine import EngineError


def _write_uncompressed_geotiff(path: Path, arr: np.ndarray, transform, epsg: int, nodata=None):
    """Minimal pure-Python GeoTIFF writer (zero GDAL dependency)."""
    bands = [arr] if arr.ndim == 2 else [arr[i] for i in range(arr.shape[0])]
    h, w = bands[0].shape
    nb = len(bands)
    dt = bands[0].dtype
    if dt == np.float32:
        bps, sf = 32, 3
    else:
        raise ValueError(dt)
    interleaved = np.stack(bands, axis=-1).astype(dt.newbyteorder("<"), copy=False)
    pixel_bytes = interleaved.tobytes()

    scale_x = abs(float(transform[1]))
    scale_y = abs(float(transform[5]))
    tie = struct.pack("<6d", 0.0, 0.0, 0.0, float(transform[0]), float(transform[3]), 0.0)
    scale = struct.pack("<3d", scale_x, scale_y, 0.0)
    model_type = 2 if epsg == 4326 else 1
    crs_key = 2048 if epsg == 4326 else 3072
    geokeys = struct.pack("<16H", 1, 1, 0, 3, 1024, 0, 1, model_type, 1025, 0, 1, 1, crs_key, 0, 1, epsg)
    bps_blob = struct.pack(f"<{nb}H", *([bps] * nb))
    sf_blob = struct.pack(f"<{nb}H", *([sf] * nb))

    cursor = 8 + len(pixel_bytes)
    extras = []

    def alloc(blob: bytes) -> int:
        nonlocal cursor
        if cursor & 1:
            cursor += 1
        off = cursor
        extras.append((off, blob))
        cursor += len(blob)
        return off

    scale_off = alloc(scale)
    tie_off = alloc(tie)
    gk_off = alloc(geokeys)
    bps_val = alloc(bps_blob) if nb > 2 else int.from_bytes(bps_blob.ljust(4, b"\0"), "little")
    sf_val = alloc(sf_blob) if nb > 2 else int.from_bytes(sf_blob.ljust(4, b"\0"), "little")
    entries = [
        (256, 4, 1, w),
        (257, 4, 1, h),
        (258, 3, nb, bps_val),
        (259, 3, 1, 1),
        (262, 3, 1, 1),
        (273, 4, 1, 8),
        (277, 3, 1, nb),
        (278, 4, 1, h),
        (279, 4, 1, len(pixel_bytes)),
        (284, 3, 1, 1),
        (339, 3, nb, sf_val),
        (33550, 12, 3, scale_off),
        (33922, 12, 6, tie_off),
        (34735, 3, 16, gk_off),
    ]
    if nodata is not None:
        nd_bytes = f"{nodata}\0".encode("ascii")
        nd_val = alloc(nd_bytes) if len(nd_bytes) > 4 else int.from_bytes(nd_bytes.ljust(4, b"\0"), "little")
        entries.append((42113, 2, len(nd_bytes), nd_val))
    entries.sort(key=lambda e: e[0])

    if cursor & 1:
        cursor += 1
    ifd_off = cursor
    out = bytearray(ifd_off + 2 + len(entries) * 12 + 4)
    out[0:8] = struct.pack("<2sHI", b"II", 42, ifd_off)
    out[8 : 8 + len(pixel_bytes)] = pixel_bytes
    for off, blob in extras:
        out[off : off + len(blob)] = blob
    struct.pack_into("<H", out, ifd_off, len(entries))
    pos = ifd_off + 2
    for tag, typ, cnt, val in entries:
        struct.pack_into("<HHII", out, pos, tag, typ, cnt, val)
        pos += 12
    struct.pack_into("<I", out, pos, 0)
    path.write_bytes(out)


class _RangeServer:
    """Thread-safe loopback HTTP Range server with strong ETag, If-Match, and request log."""

    def __init__(self, files: dict[str, bytes]):
        self.files = files
        self.etag = '"py-etag-v1"'
        self.requests: list[tuple[str, str, str | None, str | None]] = []
        self._lock = threading.Lock()
        parent = self

        class Handler(http.server.BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, format, *args):
                return

            def _serve(self, send_body: bool):
                path_only = self.path.split("?", 1)[0]
                if_match = self.headers.get("If-Match")
                range_hdr = self.headers.get("Range")
                with parent._lock:
                    parent.requests.append((self.command, path_only, range_hdr, if_match))
                    etag = parent.etag
                blob = parent.files.get(path_only)
                if blob is None:
                    self.send_response(404)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                if if_match is not None and if_match != etag:
                    self.send_response(412)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                if not send_body:
                    self.send_response(200)
                    self.send_header("Content-Length", str(len(blob)))
                    self.send_header("ETag", etag)
                    self.send_header("Accept-Ranges", "bytes")
                    self.end_headers()
                    return
                assert range_hdr and range_hdr.startswith("bytes=")
                a_s, b_s = range_hdr[len("bytes=") :].split("-", 1)
                start = int(a_s)
                end = min(int(b_s), len(blob) - 1)
                chunk = blob[start : end + 1]
                self.send_response(206)
                self.send_header("Content-Length", str(len(chunk)))
                self.send_header("Content-Range", f"bytes {start}-{end}/{len(blob)}")
                self.send_header("ETag", etag)
                self.send_header("Accept-Ranges", "bytes")
                self.end_headers()
                self.wfile.write(chunk)

            def do_HEAD(self):
                self._serve(False)

            def do_GET(self):
                self._serve(True)

        class ThreadedTCPServer(socketserver.ThreadingMixIn, socketserver.TCPServer):
            allow_reuse_address = True
            daemon_threads = True

        self._httpd = ThreadedTCPServer(("127.0.0.1", 0), Handler)
        self.port = self._httpd.server_address[1]
        self._thread = threading.Thread(target=self._httpd.serve_forever, daemon=True)
        self._thread.start()

    def drain(self):
        with self._lock:
            out = list(self.requests)
            self.requests.clear()
            return out

    def set_etag(self, etag: str):
        with self._lock:
            self.etag = etag

    def close(self):
        self._httpd.shutdown()
        self._httpd.server_close()


def test_python_header_cache_geotiff_and_skv(tmp_path: Path):
    rng = np.random.default_rng(7)
    arr = rng.uniform(1.0, 500.0, size=(4, 128, 128)).astype(np.float32)
    arr[:, 10:15, 10:15] = -9999.0
    tif_path = tmp_path / "demo.tif"
    _write_uncompressed_geotiff(tif_path, arr, (0.0, 1.0, 0.0, 128.0, 0.0, -1.0), epsg=3857, nodata=-9999.0)

    # Compile to SKV using Skarve itself (zero GDAL needed).
    skv_path = tmp_path / "demo.skv"
    with skarve.Skarve() as sk:
        with sk.infuse(tif_path) as local_src:
            local_src.compile(skv_path, chunk_edge=64, summaries=True)

    srv = _RangeServer({"/demo.tif": tif_path.read_bytes(), "/demo.skv": skv_path.read_bytes()})
    poly = {
        "type": "Polygon",
        "coordinates": [[[12.5, 12.5], [104.25, 12.5], [104.25, 98.75], [12.5, 98.75], [12.5, 12.5]]],
    }
    outside_poly = {
        "type": "Polygon",
        "coordinates": [[[500.0, 500.0], [520.0, 500.0], [520.0, 520.0], [500.0, 520.0], [500.0, 500.0]]],
    }
    try:
        # 1. Cold open GeoTIFF with presigned query token -> export bytes and .skhd file.
        url_a = f"http://127.0.0.1:{srv.port}/demo.tif?sig_token=SECRET-ALPHA"
        url_b = f"http://127.0.0.1:{srv.port}/demo.tif?sig_token=SECRET-BETA"
        with skarve.Skarve() as sk:
            with sk.infuse({"location": url_a, "http": {"allow_http": True, "fused_open": True}}) as src:
                assert len(srv.drain()) >= 1
                expected = src.carve(poly, metrics=["sum", "support", "mean", "min", "max", "median"])
                expected_zonal = skarve.zonal_stats([poly], src, ["sum", "mean", "median"], output="records")
                srv.drain()
                header_bytes = src.export_header()
                assert isinstance(header_bytes, bytes)
                assert header_bytes[:4] == b"SKHD"
                assert b"SECRET-ALPHA" not in header_bytes
                skhd_file = tmp_path / "demo.skhd"
                info = src.export_header(skhd_file)
                assert info["format"] == "geotiff"
                assert skhd_file.read_bytes() == header_bytes
                srv.drain()

        # 2. Zero-RTT cold open with rotated presigned URL + bytes cache.
        with skarve.Skarve() as sk:
            spec = {"location": url_b, "http": {"allow_http": True, "header_cache": header_bytes}}
            with sk.infuse(spec) as cached_src:
                assert srv.drain() == [], "header_cache open must issue 0 HTTP requests"
                actual = cached_src.carve(poly, metrics=["sum", "support", "mean", "min", "max", "median"])
                assert actual["bands"] == expected["bands"]
                reqs = srv.drain()
                assert all(im == '"py-etag-v1"' for m, _, _, im in reqs if m == "GET")
                assert any(m == "GET" and rng_h == "bytes=0-0" for m, _, rng_h, _ in reqs)

        # 3. Direct zonal_stats with header_cache file path (.skhd) on plain URL (uses HEAD verify).
        url_plain = f"http://127.0.0.1:{srv.port}/demo.tif"
        zonal_actual = skarve.zonal_stats(
            [poly],
            {"location": url_plain, "http": {"allow_http": True, "header_cache": skhd_file}},
            ["sum", "mean", "median"],
            crs="EPSG:3857",
            output="records",
        )
        assert zonal_actual == expected_zonal
        plain_reqs = srv.drain()
        assert sum(1 for m, *_ in plain_reqs if m == "HEAD") == 1

        # 4. Remote SKV with directory included in SKHD snapshot.
        skv_url = f"http://127.0.0.1:{srv.port}/demo.skv"
        with skarve.Skarve() as sk:
            with sk.infuse({
                "location": skv_url,
                "format": "skv",
                "use_summaries": True,
                "http": {"allow_http": True, "fused_open": True},
            }) as skv_src:
                base_open_gets = sum(1 for m, *_ in srv.drain() if m == "GET")
                expected_skv = skv_src.carve(poly, metrics=["sum", "support", "mean", "min", "max"])
                base_query_gets = sum(1 for m, *_ in srv.drain() if m == "GET")
                skv_header = skv_src.export_header(include_directory=True)
                assert skv_header[:4] == b"SKHD"
                srv.drain()

        with skarve.Skarve() as sk:
            with sk.infuse({
                "location": f"{skv_url}?sig_token=ROTATED",
                "format": "skv",
                "use_summaries": True,
                "http": {"allow_http": True, "header_cache": skv_header},
            }) as skv_cached:
                assert srv.drain() == [], "cached SKV open must issue 0 HTTP requests"
                actual_skv = skv_cached.carve(poly, metrics=["sum", "support", "mean", "min", "max"])
                assert actual_skv["bands"] == expected_skv["bands"]
                skv_reqs = srv.drain()
                payload_gets = sum(1 for m, _, rng_h, _ in skv_reqs if m == "GET" and rng_h != "bytes=0-0")
                assert payload_gets < base_open_gets + base_query_gets
                assert any(m == "GET" and rng_h == "bytes=0-0" for m, _, rng_h, _ in skv_reqs)

        # 5b. Opt-in assume_immutable skips trailing HEAD in infuse & zonal_stats while enforcing If-Match.
        with skarve.Skarve() as sk:
            with sk.infuse({
                "location": url_plain,
                "http": {"allow_http": True, "header_cache": header_bytes, "assume_immutable": True},
            }) as imm_src:
                assert srv.drain() == []
                imm_res = imm_src.carve(poly, metrics=["sum", "support", "mean", "min", "max", "median"])
                assert imm_res["bands"] == expected["bands"]
                imm_reqs = srv.drain()
                assert sum(1 for m, *_ in imm_reqs if m == "HEAD") == 0
                assert imm_reqs and all(m == "GET" and im == '"py-etag-v1"' for m, _, _, im in imm_reqs)

        zonal_imm = skarve.zonal_stats(
            [poly],
            {"location": url_plain, "http": {"allow_http": True, "header_cache": header_bytes, "assume_immutable": True}},
            ["sum", "mean", "median"],
            crs="EPSG:3857",
            output="records",
        )
        assert zonal_imm == expected_zonal
        zonal_imm_reqs = srv.drain()
        assert sum(1 for m, *_ in zonal_imm_reqs if m == "HEAD") == 0
        assert zonal_imm_reqs and all(im == '"py-etag-v1"' for m, _, _, im in zonal_imm_reqs if m == "GET")

        # 6. Fail-closed checks: tamper, wrong URL, bad Python types, weak+immutable, mutated server ETag.
        bad_bytes = bytearray(header_bytes)
        bad_bytes[-1] ^= 0xFF
        with skarve.Skarve() as sk:
            with pytest.raises(EngineError):
                sk.infuse({"location": url_b, "http": {"allow_http": True, "header_cache": bytes(bad_bytes)}})
            with pytest.raises(EngineError):
                sk.infuse({
                    "location": f"http://127.0.0.1:{srv.port}/other.tif",
                    "http": {"allow_http": True, "header_cache": header_bytes},
                })
            with pytest.raises(EngineError):
                sk.infuse({
                    "location": url_plain,
                    "http": {
                        "allow_http": True,
                        "header_cache": header_bytes,
                        "require_strong_etag": False,
                        "assume_immutable": True,
                    },
                })
            with pytest.raises(TypeError):
                sk.infuse({"location": url_b, "http": {"allow_http": True, "header_cache": 12345}})
            with pytest.raises(ValueError):
                sk.infuse({
                    "location": url_b,
                    "http": {
                        "allow_http": True,
                        "header_cache": header_bytes,
                        "header_cache_path": str(skhd_file),
                    },
                })

        srv.set_etag('"py-etag-v2"')
        with skarve.Skarve() as sk:
            with sk.infuse({"location": url_b, "http": {"allow_http": True, "header_cache": header_bytes}}) as stale:
                with pytest.raises(EngineError):
                    stale.carve(outside_poly, metrics=["sum"])
            with sk.infuse({"location": url_b, "http": {"allow_http": True, "header_cache": header_bytes}}) as stale2:
                with pytest.raises(EngineError):
                    stale2.carve(poly, metrics=["sum"])
            with sk.infuse({
                "location": url_plain,
                "http": {"allow_http": True, "header_cache": header_bytes, "assume_immutable": True},
            }) as stale_imm:
                with pytest.raises(EngineError):
                    stale_imm.carve(poly, metrics=["sum"])
    finally:
        srv.close()


def test_python_auto_skv_chunk_edge(tmp_path: Path):
    arr_mb = np.ones((3, 520, 520), dtype=np.float32)
    tif_mb = tmp_path / "mb520.tif"
    _write_uncompressed_geotiff(tif_mb, arr_mb, (0.0, 1.0, 0.0, 520.0, 0.0, -1.0), epsg=3857)
    arr_small = np.ones((3, 300, 300), dtype=np.float32)
    tif_small = tmp_path / "mb300.tif"
    _write_uncompressed_geotiff(tif_small, arr_small, (0.0, 1.0, 0.0, 300.0, 0.0, -1.0), epsg=3857)
    arr_sb = np.ones((1, 520, 520), dtype=np.float32)
    tif_sb = tmp_path / "sb520.tif"
    _write_uncompressed_geotiff(tif_sb, arr_sb, (0.0, 1.0, 0.0, 520.0, 0.0, -1.0), epsg=3857)
    with skarve.Skarve() as sk:
        with sk.infuse(tif_mb) as src_mb:
            rec_auto = src_mb.compile(tmp_path / "mb_auto.skv")
            assert rec_auto["chunk_edge"] == 128
            assert rec_auto["predictor"] == "byte_delta_v1"
            rec_256 = src_mb.compile(tmp_path / "mb_256.skv", chunk_edge=256)
            assert rec_256["chunk_edge"] == 256
        with sk.infuse(tif_small) as src_small:
            rec_small = src_small.compile(tmp_path / "mb_small.skv")
            assert rec_small["chunk_edge"] == 256
            assert rec_small["predictor"] == "byte_delta_v1"
        with sk.infuse(tif_sb) as src_sb:
            rec_sb = src_sb.compile(tmp_path / "sb_auto.skv")
            assert rec_sb["chunk_edge"] == 256
            assert rec_sb["predictor"] == "byte_delta_v1"
