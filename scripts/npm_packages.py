"""What the npm packages consist of.

`@skarve/engine` has the JavaScript, and the Rust source for systems without a package of their own.
Its optional dependencies are the packages in `SYSTEMS`, which hold nothing but a finished library.
npm installs the one that fits, and `bindings/node/platform.mjs` finds it.
"""
from __future__ import annotations

import json
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
NODE = ROOT / "bindings/node"
NAME = "@skarve/engine"

# The end of the name of each package, what it is for, and how npm tells whether it fits.
SYSTEMS = {
    "darwin-arm64": ("macOS on Apple silicon", {"os": ["darwin"], "cpu": ["arm64"]}),
    "darwin-x64": ("macOS on Intel", {"os": ["darwin"], "cpu": ["x64"]}),
    "linux-arm64": ("Linux with glibc on ARM", {"os": ["linux"], "cpu": ["arm64"], "libc": ["glibc"]}),
    "linux-arm64-musl": ("Alpine Linux on ARM", {"os": ["linux"], "cpu": ["arm64"], "libc": ["musl"]}),
    "linux-x64": ("Linux with glibc on x86-64", {"os": ["linux"], "cpu": ["x64"], "libc": ["glibc"]}),
    "linux-x64-musl": ("Alpine Linux on x86-64", {"os": ["linux"], "cpu": ["x64"], "libc": ["musl"]}),
    "win32-x64": ("Windows on x86-64", {"os": ["win32"], "cpu": ["x64"]}),
}
README = """\
# {name}

The library of [Skarve](https://github.com/FlorentCf/skarve) for {system}. Install
[`@skarve/engine`](https://www.npmjs.com/package/@skarve/engine) instead, which uses this package:

```sh
npm install @skarve/engine
```

`THIRD_PARTY_NOTICES.json` and `notices` have the licenses of everything that is compiled in.
"""


def description() -> dict:
    """The `package.json` of the repository."""
    return json.loads((NODE / "package.json").read_text(encoding="utf-8"))


def write_main(folder: Path, source: Path) -> None:
    """Write the files of `@skarve/engine` with the source in a folder of Cargo."""
    package = description()
    files = [name for name in package["files"] if (NODE / name).is_file()]
    for name in files:
        shutil.copy2(NODE / name, folder / name)
    for name in ("LICENSE", "NOTICE"):
        shutil.copy2(ROOT / name, folder / name)
    shutil.copytree(source, folder / "native_source" / source.name)
    package.pop("private")
    package["scripts"] = {"install": "node install.mjs"}
    package["files"] = [*files, "native_source", "LICENSE", "NOTICE"]
    package["optionalDependencies"] = {f"{NAME}-{system}": package["version"] for system in SYSTEMS}
    _write_json(folder / "package.json", package)


def write_finished(folder: Path, system: str, library: Path, notices: Path, manifest: dict) -> None:
    """Write the files of the package with the library for a system."""
    label, fits = SYSTEMS[system]
    main = description()
    package = {
        "name": f"{NAME}-{system}",
        "version": main["version"],
        "description": f"The library of Skarve for {label}. Install {NAME} instead",
        **{key: main[key] for key in ("homepage", "bugs", "repository", "license", "engines")},
        **fits,
        # Yarn otherwise leaves it in an archive, from which no system can load a library.
        "preferUnplugged": True,
        "files": [library.name, "notices", "THIRD_PARTY_NOTICES.json", "LICENSE", "NOTICE", "THIRD_PARTY.md"],
    }
    shutil.copy2(library, folder / library.name)
    shutil.copytree(notices, folder / "notices")
    for name in ("LICENSE", "NOTICE", "THIRD_PARTY.md"):
        shutil.copy2(ROOT / name, folder / name)
    (folder / "README.md").write_text(README.format(name=package["name"], system=label), encoding="utf-8")
    _write_json(folder / "THIRD_PARTY_NOTICES.json", manifest)
    _write_json(folder / "package.json", package)


def find_npm() -> str:
    npm = shutil.which("npm.cmd" if sys.platform == "win32" else "npm")
    if npm is None:
        raise SystemExit("Install npm, which makes its packages")
    return npm


def pack(folder: Path, output: Path) -> None:
    """Let npm make the archive of a package."""
    command = [find_npm(), "pack", "--ignore-scripts", "--pack-destination", str(output)]
    subprocess.run(command, cwd=folder, check=True)


def _write_json(path: Path, content: dict) -> None:
    path.write_text(json.dumps(content, indent=2) + "\n", encoding="utf-8")
