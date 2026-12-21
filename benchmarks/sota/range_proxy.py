#!/usr/bin/env python3
"""Metered threaded HTTP/1.1 range server for controlled remote-access benchmarks.

Supports:
- Multiple files mounted under clean URL paths (both .tif and .skv)
- Strong ETag, Accept-Ranges: bytes, conditional If-Match (compatible with both
  Skarve's strict conditional range reader and GDAL /vsicurl/)
- Optional configurable per-request emulated WAN RTT (e.g. 0 ms loopback vs 35 ms WAN)
- Exact thread-safe counters of HEAD requests, GET requests, 206/200/412 statuses,
  and physical body bytes transferred (resettable between individual benchmark runs)
"""
from __future__ import annotations

from contextlib import contextmanager
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import re
import threading
import time


class MeteredRangeServer(ThreadingHTTPServer):
    allow_reuse_address = True
    daemon_threads = True

    def __init__(self, files: dict[str, Path], *, rtt_ms: float = 0.0):
        self.files: dict[str, dict] = {}
        for name, raw_path in files.items():
            p = Path(raw_path).resolve(strict=True)
            h = hashlib.sha256()
            with p.open("rb") as f:
                for chunk in iter(lambda: f.read(1 << 20), b""):
                    h.update(chunk)
            self.files["/" + name.lstrip("/")] = {
                "path": p,
                "length": p.stat().st_size,
                "etag": f'"{h.hexdigest()}"',
            }
        self.rtt_s = max(0.0, float(rtt_ms)) / 1000.0
        self.lock = threading.Lock()
        self.reset_metrics()
        super().__init__(("127.0.0.1", 0), _RangeHandler)

    def url_for(self, name: str) -> str:
        return f"http://127.0.0.1:{self.server_port}/{name.lstrip('/')}"

    def reset_metrics(self) -> None:
        with self.lock:
            self.head_requests = 0
            self.get_requests = 0
            self.body_bytes = 0
            self.status_counts: dict[int, int] = {}

    def snapshot_metrics(self) -> dict:
        with self.lock:
            return {
                "head_requests": self.head_requests,
                "get_requests": self.get_requests,
                "total_requests": self.head_requests + self.get_requests,
                "body_bytes": self.body_bytes,
                "status_counts": dict(self.status_counts),
                "emulated_rtt_ms": round(self.rtt_s * 1000.0, 2),
            }


class _RangeHandler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *args):
        pass

    def _sleep_rtt(self):
        if self.server.rtt_s > 0:
            time.sleep(self.server.rtt_s)

    def _record(self, method: str, status: int, body_bytes: int = 0):
        with self.server.lock:
            if method == "HEAD":
                self.server.head_requests += 1
            elif method == "GET":
                self.server.get_requests += 1
            self.server.body_bytes += body_bytes
            self.server.status_counts[status] = self.server.status_counts.get(status, 0) + 1

    def _send_headers(self, status: int, length: int, etag: str | None = None, content_range: str | None = None):
        self.send_response(status)
        self.send_header("Content-Length", str(length))
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Connection", "keep-alive")
        if etag:
            self.send_header("ETag", etag)
        if content_range:
            self.send_header("Content-Range", content_range)
        self.end_headers()

    def do_HEAD(self):
        self._sleep_rtt()
        clean_path = self.path.split("?", 1)[0]
        entry = self.server.files.get(clean_path)
        if entry is None:
            self._record("HEAD", 404, 0)
            self._send_headers(404, 0)
            return
        self._record("HEAD", 200, 0)
        self._send_headers(200, entry["length"], etag=entry["etag"])

    def do_GET(self):
        self._sleep_rtt()
        clean_path = self.path.split("?", 1)[0]
        entry = self.server.files.get(clean_path)
        if entry is None:
            self._record("GET", 404, 0)
            self._send_headers(404, 0)
            return

        if_match = self.headers.get("If-Match")
        if if_match and if_match != "*" and if_match != entry["etag"]:
            self._record("GET", 412, 0)
            self._send_headers(412, 0, etag=entry["etag"])
            return

        length = entry["length"]
        rng = self.headers.get("Range")
        if rng:
            m = re.fullmatch(r"bytes=(\d+)-(\d*)", rng.strip())
            if not m:
                self._record("GET", 416, 0)
                self._send_headers(416, 0, etag=entry["etag"])
                return
            start = int(m.group(1))
            end = int(m.group(2)) if m.group(2) else (length - 1)
            end = min(end, length - 1)
            if start > end or start >= length:
                self._record("GET", 416, 0)
                self._send_headers(416, 0, etag=entry["etag"])
                return
            count = end - start + 1
            with entry["path"].open("rb") as f:
                f.seek(start)
                body = f.read(count)
            self._record("GET", 206, len(body))
            self._send_headers(206, len(body), etag=entry["etag"], content_range=f"bytes {start}-{end}/{length}")
            try:
                self.wfile.write(body)
            except (BrokenPipeError, ConnectionResetError):
                pass
        else:
            body = entry["path"].read_bytes()
            self._record("GET", 200, len(body))
            self._send_headers(200, len(body), etag=entry["etag"])
            try:
                self.wfile.write(body)
            except (BrokenPipeError, ConnectionResetError):
                pass


@contextmanager
def metered_range_server(files: dict[str, Path], *, rtt_ms: float = 0.0):
    server = MeteredRangeServer(files, rtt_ms=rtt_ms)
    thread = threading.Thread(target=lambda: server.serve_forever(poll_interval=0.01), daemon=True)
    thread.start()
    try:
        yield server
    finally:
        server.shutdown()
        thread.join(timeout=5)
        server.server_close()
