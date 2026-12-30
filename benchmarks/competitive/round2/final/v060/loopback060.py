"""Controlled object server, SKHD wire reader and redacted public trace format."""
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import re
import struct
import threading
import time
from urllib.parse import urlsplit
import zlib

V1, V2, WEAK = '"rev-one"', '"rev-two"', 'W/"rev-one"'
OLD, NEW, MARK = "fixtureAlpha963", "fixtureBeta782", "testField873"
KEY = "probeKey"
LIMIT = 4 << 20


def clean(text):
    return not any(x.encode() in text for x in (OLD, NEW, MARK, KEY))


class Socket(ThreadingHTTPServer):
    daemon_threads = True
    request_queue_size = 64


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *args):
        pass

    def serve(self):
        obj = self.server.obj
        parts = urlsplit(self.path)
        hdr = self.headers.get("If-Match")
        match = re.fullmatch(r"bytes=(\d+)-(\d+)", self.headers.get("Range", ""))
        lo, hi = map(int, match.groups()) if match else (-1, -1)
        head = self.command == "HEAD"
        key = {KEY+"="+OLD: "A", KEY+"="+NEW: "B", "": "-"}.get(parts.query, "?")
        with obj.lock:
            etag = obj.etag
            blob = obj.changed if etag == V2 else obj.blob
            hi = min(hi, len(blob)-1)
            if parts.path != obj.path:
                code = 404
            elif hdr is not None and hdr != etag and not obj.ignore:
                code = 412
            elif head:
                code = 200
            elif not (0 <= lo <= hi):
                code = 416
            else:
                code = 206
            label = {V1: 1, V2: 2, WEAK: 3, None: 0}
            obj.log.append([self.command, lo, hi, code, label.get(hdr, -1), label.get(etag, -1),
                            key, self.headers.get("X-Test-Field") == MARK])
            if code == 206 and hi > 0 and obj.flip:
                obj.flip = False
                obj.etag = V2
        if obj.delay:
            # Injected latency is part of the network fixture, outside the engine.
            time.sleep(obj.delay)
        self.send_response(code)
        if code in (200, 206):
            if etag:
                self.send_header("ETag", etag)
            self.send_header("Last-Modified", "Tue, 10 May 2022 01:00:00 GMT")
            self.send_header("Accept-Ranges", "bytes")
            if code == 206:
                self.send_header("Content-Range", f"bytes {lo}-{hi}/{len(blob)}")
            self.send_header("Content-Length", str(len(blob) if head else hi-lo+1))
        else:
            self.send_header("Content-Length", "0")
        self.end_headers()
        if code == 206:
            try:
                self.wfile.write(memoryview(blob)[lo:hi+1])
            except (ConnectionResetError, BrokenPipeError):
                pass

    do_GET = do_HEAD = serve


class Object:
    def __init__(self, path):
        self.path = "/"+path.name
        self.blob = path.read_bytes()
        self.changed = self.blob[:-1]+bytes([self.blob[-1] ^ 1])
        self.digest = sha256(self.blob).hexdigest()
        self.etag, self.delay, self.flip, self.ignore = V1, 0, False, False
        self.lock = threading.Lock()
        self.log = []
        self.server = Socket(("127.0.0.1", 0), Handler)
        self.server.obj = self
        self.url = f"http://127.0.0.1:{self.server.server_port}"+self.path
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *exc):
        self.server.shutdown()
        self.server.server_close()
        self.thread.join()

    def drain(self):
        with self.lock:
            trace, self.log = self.log, []
        return trace

    def reset(self):
        with self.lock:
            self.etag, self.delay, self.flip, self.ignore = V1, 0, False, False

    def call(self, fn, projection=lambda result: result):
        start = time.perf_counter_ns()
        try:
            result = fn()
        except Exception as exc:
            text = str(exc)
            row = dict(error=type(exc).__name__, safe=clean(text.encode()),
                       hints=[s for s in ("invalidated", "412", "checksum", "etag", "header",
                            "limit", "length", "strong", "immutable", "manifest", "budget",
                            "verification", "truncated", "location", "version", "magic", "base64")
                              if s in text.lower()])
        else:
            elapsed = time.perf_counter_ns()-start
            return dict(us=elapsed//1000, req=self.drain(), answer=projection(result))
        row.update(us=(time.perf_counter_ns()-start)//1000, req=self.drain())
        return row


def decode(raw, obj, kind):
    """Check actual inflated bytes, all range offsets and the original source bytes independently."""
    payload = zlib.decompress(raw[44:])
    pos = 0

    def take(n):
        nonlocal pos
        data = payload[pos:pos+n]
        pos += n
        if len(data) != n:
            raise ValueError("short field")
        return data

    def number(n=4):
        return int.from_bytes(take(n), "little")

    def field():
        return take(number())

    tag, key, size, etag, stamp = number(1), field(), number(8), field(), field()
    ranges = []
    end = 0
    for _ in range(number()):
        offset, length = number(8), number()
        buf = take(length)
        if not (length and end <= offset < offset+length <= len(obj.blob)
                and obj.blob[offset:offset+length] == buf):
            raise ValueError("bad source range")
        ranges.append([offset, length])
        end = offset+length
    total = sum(v[1] for v in ranges)
    return dict(magic=raw[:4].decode(), version=struct.unpack_from("<I",raw,4)[0],
                format=tag == (1 if kind == "geotiff" else 2), length=len(raw), data=total,
                limit=total+128*len(ranges), ranges=ranges, total_bytes=size == len(obj.blob),
                canonical=key == obj.url.encode(), strong=etag == V1.encode("ascii"),
                declared=struct.unpack_from("<I", raw, 40)[0], inflated=len(payload),
                complete=pos == len(payload), safe=clean(raw) and clean(payload) and clean(stamp),
                sha256=sha256(raw).hexdigest())
