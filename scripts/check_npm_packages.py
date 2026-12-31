#!/usr/bin/env python3
"""Install `@skarve/engine` as a user would, and check it.

    python scripts/check_npm_packages.py FOLDER

npm gets the packages of Skarve from the folder, and all others from its registry. It must choose the
right one for this system, so the folder can have those for all systems. The results for some zones
of a small raster are compared with sums over the pixels. `--image node:20-alpine` does all that in
a container.
"""
from __future__ import annotations

import argparse
import base64
from contextlib import contextmanager
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import threading
from urllib.parse import unquote

from check_installed_wheel import box, compare_rows, expected, write_raster

NAME = "@skarve/engine"
ZONES = [(3, 4, 40, 30), (0.5, 0.25, 299.75, 199.5), (100.1, 50.2, 100.7, 50.9)]
CHECK = """
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Skarve, zonalStats } from '@skarve/engine';

const { zones, rows } = JSON.parse(readFileSync('expected.json', 'utf8'));
for (const threads of [1, 2]) {
  const found = await zonalStats(zones, 'raster.tif', Object.keys(rows[0]), { threads });
  assert.ok(Array.isArray(found));
  assert.equal(found.length, rows.length, 'expected one row per zone');
  for (const [i, row] of found.entries()) {
    assert.deepEqual(Object.keys(row).sort(), Object.keys(rows[i]).sort());
    for (const [name, value] of Object.entries(rows[i])) {
      assert.ok(Number.isFinite(row[name]), `${name} is ${row[name]}`);
      assert.ok(Math.abs(row[name] - value) <= 1e-9 * Math.max(1, Math.abs(value)), `${name} is ${row[name]}`);
    }
  }
}
const sk = new Skarve();
try {
  await assert.rejects(
    () => sk.inspectGeoParquet('__missing__.parquet'),
    err => !String(err?.message ?? err).includes('built without'),
    'GeoParquet 2.0 feature missing from prebuilt npm package',
  );
} finally {
  await sk.close();
}
console.log(`Node ${process.version} on ${process.platform}-${process.arch}: the statistics are right`);
"""


def read_packages(folder: Path) -> dict[str, tuple[dict, bytes]]:
    """What each archive says about itself, and its bytes, by the name of the package."""
    packages = {}
    for archive in sorted(folder.glob("*.tgz")):
        with tarfile.open(archive) as files:
            package = json.load(files.extractfile("package/package.json"))
        packages[package["name"]] = package, archive.read_bytes()
    return packages


class Registry(BaseHTTPRequestHandler):
    """Answers for a package, and for its archive below that."""

    packages: dict[str, tuple[dict, bytes]] = {}

    def do_GET(self):
        name, _, archive = unquote(self.path).removeprefix("/").partition("/-/")
        if name not in self.packages:
            return self.answer(404, b"{}")
        package, content = self.packages[name]
        if archive:
            return self.answer(200, content)
        address = f"http://127.0.0.1:{self.server.server_port}/{name}/-/package.tgz"
        integrity = f"sha512-{base64.b64encode(hashlib.sha512(content).digest()).decode()}"
        package = {**package, "dist": {"tarball": address, "integrity": integrity}}
        version = package["version"]
        about = {"name": name, "dist-tags": {"latest": version}, "versions": {version: package}}
        self.answer(200, json.dumps(about).encode())

    def answer(self, status: int, content: bytes) -> None:
        self.send_response(status)
        self.send_header("Content-Length", str(len(content)))
        self.end_headers()
        self.wfile.write(content)

    def log_message(self, *_):
        pass


@contextmanager
def serve(packages: dict[str, tuple[dict, bytes]]):
    """A registry with some packages. Gives its port."""
    Registry.packages = packages
    with ThreadingHTTPServer(("127.0.0.1", 0), Registry) as server:
        thread = threading.Thread(target=server.serve_forever)
        thread.start()
        try:
            yield server.server_port
        finally:
            # The thread must not wait for a socket that is closed. On Windows, that is an error.
            server.shutdown()
            thread.join()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--image", help="a container to install it in, such as node:20-alpine")
    args = parser.parse_args()
    packages = read_packages(args.folder)
    if NAME not in packages:
        parser.error(f"there is no {NAME} in {args.folder}")
    main_package, _ = packages[NAME]

    with (
        serve(packages) as port,
        tempfile.TemporaryDirectory(prefix="skarve-npm-", ignore_cleanup_errors=True) as temporary,
    ):
        folder = Path(temporary)
        zones = [box(*zone) for zone in ZONES]
        write_raster(folder / "raster.tif")
        rows = [expected(*zone) for zone in ZONES]
        (folder / "expected.json").write_text(json.dumps({"zones": zones, "rows": rows}))
        (folder / "zone.json").write_text(json.dumps(zones[0]))
        (folder / "check.mjs").write_text(CHECK)

        def run(program: str, *arguments: str) -> str:
            if args.image:
                command = ["docker", "run", "--rm", "--network", "host", "-v", f"{folder}:/work", "-w", "/work",
                           "-e", "HOME=/tmp", args.image, program]
            else:
                target = f"{program}.cmd" if os.name == "nt" and program != "node" else program
                resolved = shutil.which(target)
                if resolved is None:
                    raise SystemExit(f"{target} is not on PATH")
                command = [resolved]
            done = subprocess.run([*command, *arguments], cwd=folder, stdout=subprocess.PIPE, encoding="utf-8")
            if done.returncode:
                raise SystemExit(f"{program} {' '.join(arguments)} failed ({done.returncode}): {done.stdout}")
            return done.stdout

        registry = f"--@skarve:registry=http://127.0.0.1:{port}"
        run("npm", "install", "--ignore-scripts", "--no-audit", "--no-fund", registry, NAME)
        installed = sorted(path.name for path in (folder / "node_modules/@skarve").iterdir())
        if len(installed) != 2 or installed[0] != "engine":
            raise SystemExit(f"npm has installed {', '.join(installed)}")
        print(f"npm has installed {' and '.join(installed)}")
        # This runs the scripts. That of Skarve finds the library, and builds none.
        run("npm", "rebuild")
        if (folder / "node_modules/@skarve/engine/native").exists():
            raise SystemExit("npm has built a library")
        print(run("node", "check.mjs"), end="")

        version = run("npx", "skarve", "--version").split()[1]
        if version != main_package["version"]:
            raise SystemExit(f"the command has version {version}")
        answer = run("npx", "skarve", "zonal-stats", "zone.json", "raster.tif",
                     "--stats", ",".join(rows[0]), "--crs", "EPSG:32631", "--format", "json")
        compare_rows(json.loads(answer), [rows[0]])
        print(f"the command skarve {version} works as well")


if __name__ == "__main__":
    main()
