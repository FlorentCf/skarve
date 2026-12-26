"""Independent controls for HTTP access and resource-constrained experiments."""
from __future__ import annotations

from contextlib import contextmanager
import importlib.util
from pathlib import Path
import re
import selectors
import threading
import time

PROXY = Path(__file__).resolve().parents[1] / "sota/range_proxy.py"


class BudgetExceeded(RuntimeError):
    def __init__(self, value, limit):
        super().__init__(f"Worker reached {value:.3f} MiB, exceeds {limit} MiB RSS limit")
        self.rss_mib = value


def check_limit(pid, limit, proc=Path("/proc")):
    if limit is None:
        return
    try:
        # VmHWM catches peaks between samples, including memory already freed.
        lines = (proc / str(pid) / "status").read_text().splitlines()
    except FileNotFoundError:
        return  # The read below still requires an intact answer and its HWM.
    for line in lines:
        if line.startswith("VmHWM:"):
            current = int(line.split()[1])/1024
            if current > limit:
                raise BudgetExceeded(current, limit)
            break


def read_reply(child, limit, seconds=180):
    """Apply the deadline even to a partial line from a stalled worker."""
    import os
    chunks = []
    end = time.monotonic() + seconds
    with selectors.DefaultSelector() as selector:
        selector.register(child.stdout, selectors.EVENT_READ)
        while True:
            remaining = end - time.monotonic()
            if remaining <= 0:
                raise TimeoutError(f"{seconds} s timeout")
            ready = selector.select(min(remaining, .010) if limit else remaining)
            check_limit(child.pid, limit)
            if not ready:
                continue
            data = os.read(child.stdout.fileno(), 65536)
            if not data:
                if chunks:
                    raise RuntimeError("Incomplete worker response")
                raise RuntimeError(f"Worker exited without a result (code {child.wait(timeout=2)})")
            chunks.append(data)
            if b"\n" in data:
                return b"".join(chunks)


def in_flight_io(pid):
    try:
        values = (Path("/proc")/str(pid)/"io").read_text().splitlines()
        io = {k:int(v) for k,v in (s.split(":") for s in values)}
        return {"logical_read":io.get("rchar"), "physical_read":io.get("read_bytes")}
    except OSError:
        return {"logical_read":None, "physical_read":None}


@contextmanager
def serve(files, delay, *, suffixes=False):
    """One loopback server per paired block. Run a fresh client process each call."""
    spec = importlib.util.spec_from_file_location("range_proxy", PROXY)
    proxy = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(proxy)
    server = proxy.MeteredRangeServer(files, rtt_ms=delay)

    class Handler(server.RequestHandlerClass):
        # Avoid injecting a ~40 ms delayed ACK into a two-write response.
        disable_nagle_algorithm = True

        def do_GET(self):
            # Indexed Zarr clients request a shard's trailer by suffix. The
            # established TIFF fixture accepts only absolute byte ranges.
            if suffixes:
                token = re.fullmatch(r"bytes=-(\d+)",self.headers.get("Range",""))
                entry = self.server.files.get(self.path.split("?",1)[0])
                if token and entry:
                    start = max(0,entry["length"]-int(token.group(1)))
                    self.headers.replace_header("Range",f"bytes={start}-")
            return super().do_GET()

    server.RequestHandlerClass = Handler
    thread = threading.Thread(target=lambda: server.serve_forever(poll_interval=.01), daemon=True)
    thread.start()
    try:
        yield server
    finally:
        server.shutdown()
        thread.join(timeout=5)
        server.server_close()


def measured_call(worker, server):
    if server is None:
        return worker.call()
    server.reset_metrics()
    reply = worker.call()
    data = server.snapshot_metrics()
    reply.update(network=data, http_bytes=data["body_bytes"], http_requests=data["total_requests"])
    if reply.get("ok") and (data["get_requests"] < 1 or data["body_bytes"] < 1):
        reply.update(ok=False, status="invalid", error="No metered raster transfer")
    return reply
