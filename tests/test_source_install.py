"""What `pip install` and `npm install` build from source, with and without GDAL."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
pytestmark = pytest.mark.skipif(os.name != "posix", reason="replaces programs with shell scripts")

WITHOUT_GDAL = ["--no-default-features", "--features", "fast-codecs"]
PURE_RUST = ["--no-default-features"]


def script(path, text):
    path.write_text("#!/bin/sh\n" + text)
    path.chmod(0o755)


@pytest.fixture(params=["pip", "npm"])
def build(request, tmp_path):
    """Install from source with a `cargo` that only writes down its options."""
    if request.param == "npm" and not shutil.which("node"):
        pytest.skip("needs Node")
    name = "libraster_engine.dylib" if sys.platform == "darwin" else "libraster_engine.so"
    programs, package = tmp_path / "bin", tmp_path / "package"
    (package / "native_source" / "skarve-0").mkdir(parents=True)
    (package / "native_source" / "skarve-0" / "Cargo.toml").touch()
    programs.mkdir()
    script(
        programs / "cargo",
        f'[ "$1" = build ] || exit 0\necho "$GDAL_VERSION" "$@" > {tmp_path}/built\n'
        f'mkdir -p "$CARGO_TARGET_DIR/release"\n'
        f'touch "$CARGO_TARGET_DIR/release/{name}"\n',
    )
    if request.param == "pip":
        (package / "skarve").mkdir()
        (package / "skarve" / "__init__.py").touch()
        for name in ("setup.py", "pyproject.toml", "README.md"):
            shutil.copy(ROOT / "bindings/python" / name, package)
        for name in ("LICENSE", "NOTICE", "THIRD_PARTY.md"):
            shutil.copy(ROOT / name, package)
        command = [sys.executable, "setup.py", "build_py"]
    else:
        for name in ("install.mjs", "platform.mjs"):
            shutil.copy(ROOT / "bindings/node" / name, package)
        command = [shutil.which("node"), "install.mjs"]

    def run(gdal=None, **variables):
        if gdal:
            script(programs / "gdal-config", f"echo {gdal}\n")
        environment = {k: v for k, v in os.environ.items() if not k.startswith(("GDAL", "SKARVE"))}
        # Nothing but the programs above, and what the shell scripts need.
        tools = tmp_path / "tools"
        tools.mkdir()
        for tool in ("mkdir", "touch", "sh"):
            (tools / tool).symlink_to(shutil.which(tool))
        environment.update(PATH=f"{programs}:{tools}", HOME=str(tmp_path), **variables)
        result = subprocess.run(command, cwd=package, env=environment, capture_output=True, text=True)
        if result.returncode:
            return result.stderr
        version, *options = (tmp_path / "built").read_text().rstrip("\n").split(" ")
        # They follow the number of jobs, which can also be a setting of this computer.
        return version, options[options.index("-j") + 2 :]

    return run


@pytest.mark.parametrize(
    "gdal, variables, expected",
    [
        ("3.8.4", {}, ("", [])),
        ("3.12.1", {}, ("", [])),
        # The bindings know no later version than 3.12.
        ("3.13.0", {}, ("3.12.0", [])),
        ("3.13.0", {"GDAL_VERSION": "3.11.0"}, ("3.11.0", [])),
        (None, {}, ("", WITHOUT_GDAL)),
        ("3.4.1", {}, ("", WITHOUT_GDAL)),
        ("3.8.4", {"SKARVE_GDAL": "0"}, ("", WITHOUT_GDAL)),
        ("3.8.4", {"SKARVE_GDAL": "1"}, ("", [])),
        (None, {"GDAL_HOME": "/opt/gdal"}, ("", [])),
        ("3.8.4", {"SKARVE_PURE_RUST": "1"}, ("", PURE_RUST)),
        (None, {"SKARVE_PURE_RUST": "1"}, ("", PURE_RUST)),
    ],
)
def test_what_is_built(build, gdal, variables, expected):
    assert build(gdal, **variables) == expected


@pytest.mark.parametrize("gdal, found", [(None, "did not find it"), ("3.4.1", "found only 3.4.1")])
def test_gdal_on_request(build, gdal, found):
    assert f"Skarve needs GDAL 3.8 or later with its headers, and {found}" in build(gdal, SKARVE_GDAL="1")
