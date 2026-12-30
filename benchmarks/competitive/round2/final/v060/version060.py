"""Read the same manifests from an archived engine or the public build directory."""
from hashlib import sha256
import json
import re
import subprocess
import sys
import tomllib

from candidate060 import SHA

VERSION = "0.6.0"
FILES = (
    "Cargo.toml", "Cargo.lock", "examples/rust-consumer/Cargo.toml",
    "examples/rust-consumer/Cargo.lock", "bindings/python/pyproject.toml",
    "bindings/python/skarve/__init__.py", "bindings/node/package.json",
    "bindings/node/package-lock.json", "CITATION.cff", "CHANGELOG.md", "README.md",
    "docs/INSTALL.md", "docs/REGISTRY_PACKAGES.md", "scripts/audit_publication.py",
)


def inventory(root=None):
    raw = {name: ((root/name).read_bytes() if root else
                  subprocess.check_output(["git", "show", f"{SHA}:{name}"])) for name in FILES}
    data = {n: b.decode() for n, b in raw.items()}
    digests = {n: sha256(b).hexdigest() for n, b in raw.items()}

    def locked(name):
        item, = (p for p in tomllib.loads(data[name])["package"] if p["name"] == "skarve")
        return item["version"]

    crate = tomllib.loads(data["Cargo.toml"])["package"]
    consumer = tomllib.loads(data["examples/rust-consumer/Cargo.toml"])["dependencies"]["skarve"]
    py = tomllib.loads(data["bindings/python/pyproject.toml"])["project"]
    node = json.loads(data["bindings/node/package.json"])
    lock = json.loads(data["bindings/node/package-lock.json"])
    names = [crate["name"], py["name"], node["name"], lock["name"], lock["packages"][""]["name"]]
    versions = {
        "crate": crate["version"], "cargo_lock": locked("Cargo.lock"), "consumer": consumer["version"],
        "consumer_lock": locked("examples/rust-consumer/Cargo.lock"), "pyproject": py["version"],
        "python": re.search(r'^__version__ = "([^"]+)"', data["bindings/python/skarve/__init__.py"], re.M)[1],
        "npm": node["version"], "npm_lock": lock["version"], "npm_root": lock["packages"][""]["version"],
        "citation": re.search(r'^version: (\S+)', data["CITATION.cff"], re.M)[1],
        "changelog": re.search(r'^## (\S+)', data["CHANGELOG.md"], re.M)[1],
    }
    docs = {f: data[f].count(VERSION) for f in ("docs/REGISTRY_PACKAGES.md", "README.md", "docs/INSTALL.md")}
    return dict(names=names, versions=versions, digests=digests, mentions=docs)


def runtime(engine):
    import skarve
    progs = {"rust": [engine/"target/release/skarve"], "node": ["node", engine/"bindings/node/cli.mjs"],
             "python": [sys.executable, "-B", "-m", "skarve"]}
    data = {}
    for key, program in progs.items():
        p = subprocess.run([*program, "--version"], capture_output=True, text=True, timeout=30)
        data[key] = dict(exit=p.returncode, output=p.stdout.strip()[:120])
    return dict(cli=data, python=skarve.__version__,
                node=subprocess.check_output(["node", "--version"], text=True).strip())


def consistent(record):
    return (record["names"] == ["skarve", "skarve-engine"] + ["@skarve/engine"]*3
            and all(v == ("=" if k == "consumer" else "")+VERSION for k, v in record["versions"].items())
            and all(n > 0 for n in record["mentions"].values()))


if __name__ == "__main__":
    result = inventory()
    print(result["versions"], result["mentions"])
    sys.exit(int(not consistent(result)))
