"""What several test files use."""

import re
import signal
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urlsplit

import pytest


@pytest.fixture
def ctrl_c():
    """Ctrl-C raises KeyboardInterrupt, also if a shell that started the tests in the background has turned that off."""
    before = signal.signal(signal.SIGINT, signal.default_int_handler)
    yield
    signal.signal(signal.SIGINT, before)


@pytest.fixture
def serve():
    """Serves the files of a folder at the URL that it returns, in the parts that are asked for. `before`
    is called with the number of the first byte before each answer."""
    servers = []

    def start(folder, before=lambda first: None):
        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"
            disable_nagle_algorithm = True

            def do_GET(self):
                path = Path(folder, unquote(urlsplit(self.path).path).lstrip("/"))
                if not path.is_file():
                    self.send_response(404)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                content = path.read_bytes()
                part = re.fullmatch(r"bytes=(\d*)-(\d*)", self.headers.get("Range", ""))
                first, last = 0, len(content) - 1
                if part and part[1]:
                    first, last = int(part[1]), min(int(part[2] or last), last)
                elif part:
                    first = max(0, len(content) - int(part[2]))
                before(first)
                self.send_response(206 if part else 200)
                self.send_header("Content-Length", str(last - first + 1))
                if part:
                    self.send_header("Content-Range", f"bytes {first}-{last}/{len(content)}")
                self.send_header("Accept-Ranges", "bytes")
                self.send_header("ETag", f'"{path.stat().st_mtime_ns}"')
                self.end_headers()
                if self.command == "GET":
                    self.wfile.write(content[first : last + 1])

            do_HEAD = do_GET

            def log_message(self, *_):
                pass

        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        server.daemon_threads = True
        threading.Thread(target=server.serve_forever, daemon=True).start()
        servers.append(server)
        return f"http://127.0.0.1:{server.server_port}"

    yield start
    for server in servers:
        server.shutdown()
        server.server_close()
