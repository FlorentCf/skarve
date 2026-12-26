"""Verify fixed source snapshots and local dependencies for optional comparisons."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tarfile
import tempfile
import urllib.request

HERE = Path(__file__).resolve().parent
SOURCES = json.loads((HERE / "sources.json").read_text())


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def verified(url, file, size, expected):
    if not file.exists():
        if not url.startswith(("https://codeload.github.com/", "https://deb.debian.org/debian/")):
            raise ValueError(f"Unknown distribution server for {file.name}")
        file.parent.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(url, timeout=120) as conn:
            body = conn.read(size + 1)
        if len(body) != size or hashlib.sha256(body).hexdigest() != expected:
            raise ValueError(f"Download differs for {file.name}")
        with file.open("xb") as out:
            out.write(body)
    if file.stat().st_size != size or digest(file) != expected:
        raise ValueError(f"Archive differs for {file.name}")
    return file


def archive(work, name):
    s = SOURCES[name]
    if not re.fullmatch(r"https://codeload.github.com/[\w.-]+/[\w.-]+/tar.gz/[a-f0-9]{40}", s["url"]):
        raise ValueError("Require a pinned GitHub source")
    return verified(s["url"], work/"archives"/(name+".tar.gz"), s["bytes"], s["sha256"])


def extract(work, name):
    """Unpack once. Refuse to silently pick up a source tree from a previous build."""
    path = archive(work, name)
    root = work/"source"
    root.mkdir(exist_ok=True)
    dest = root/name
    if dest.exists():
        raise FileExistsError(dest)
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        with tarfile.open(path) as tf:
            tf.extractall(tmp, filter="data")
        tree, = Path(tmp).iterdir()
        if not tree.is_dir() or tree.is_symlink():
            raise ValueError("Expected one directory")
        tree.rename(dest)
    print("Verified", name, SOURCES[name]["sha256"])


def saga(work):
    packages = json.loads((HERE/"debian-gis.json").read_text())
    root = work/"debian"/"root"
    root.mkdir(parents=True, exist_ok=True)
    for name, info in packages.items():
        if name == "grass-core":  # GRASS 8.6 has its own conda-forge prefix.
            continue
        url = "https://deb.debian.org/debian/" + info["Filename"]
        path = verified(url, work/"archives"/(name+".deb"), int(info["Size"]), info["SHA256"])
        subprocess.run(["dpkg-deb", "--extract", path, root], check=True)


def jars(work):
    target = work/"geo-jvm"
    expected = json.loads((HERE/"geo-jvm/jars.json").read_text())
    classpath = (target/"classpath").read_text().strip().split(":")
    hashes = {p.name: digest(p) for p in map(Path, classpath)}
    if len(hashes) != len(classpath) or expected != hashes:
        raise ValueError("Unrecognized JVM classpath")
    print("Verified", len(hashes), "JARs")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("work", type=Path)
    p.add_argument("items", choices=[*SOURCES, "jars", "saga"], nargs="+")
    args = p.parse_args()
    for name in args.items:
        if name == "saga":
            saga(args.work)
        elif name == "jars":
            jars(args.work)
        else:
            extract(args.work, name)
