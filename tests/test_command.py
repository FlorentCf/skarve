"""The command `skarve` of the Python package, which is a part of the library."""

import json
import os
from pathlib import Path
import signal
import subprocess
import sys

import pytest

import skarve

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from check_installed_wheel import box, expected, write_raster  # noqa: E402

ZONES = [(3, 4, 40, 30), (0.5, 0.25, 299.75, 199.5), (100.1, 50.2, 100.7, 50.9)]
STATS = "count,mean,min,max"


@pytest.fixture
def folder(tmp_path):
    write_raster(tmp_path / "raster.tif")
    zones = {"type": "GeometryCollection", "geometries": [box(*zone) for zone in ZONES]}
    features = [{"type": "Feature", "properties": {"name": f"é {i}"}, "geometry": geometry}
                for i, geometry in enumerate(zones["geometries"])]
    collection = {"type": "FeatureCollection", "features": features}
    (tmp_path / "zones é.geojson").write_text(json.dumps(collection), encoding="utf-8")
    return tmp_path


def start(folder, *arguments, **options):
    """Start `skarve` in a folder, with its output in pipes."""
    environment = {**os.environ, "PYTHONPATH": os.pathsep.join(filter(None, sys.path))}
    pipes = dict.fromkeys(["stdin", "stdout", "stderr"], subprocess.PIPE)
    command = [sys.executable, "-m", "skarve", *arguments]
    return subprocess.Popen(command, cwd=folder, env=environment, encoding="utf-8", **{**pipes, **options})


def run(folder, *arguments, text=""):
    """What `skarve` writes, what it complains about, and its exit code."""
    process = start(folder, *arguments)
    found, complaints = process.communicate(text, timeout=60)
    return found, complaints, process.returncode


def test_the_command_measures_zones(folder):
    command = ["zonal-stats", "zones é.geojson", "raster.tif", "--crs", "EPSG:32631", "--stats", STATS]
    found, complaints, code = run(folder, *command, "--include", "name", "--format", "json")
    assert (complaints, code) == ("", 0)
    rows = json.loads(found)
    assert [row.pop("name") for row in rows] == ["é 0", "é 1", "é 2"]
    for row, zone in zip(rows, ZONES, strict=True):
        assert row == pytest.approx(expected(*zone), rel=1e-9)
    # The library writes to files as well, and reads what comes through a pipe.
    zones = (folder / "zones é.geojson").read_text(encoding="utf-8")
    command[1] = "-"
    assert run(folder, *command, "--output", "table é.csv", text=zones) == ("", "", 0)
    assert (folder / "table é.csv").read_text(encoding="utf-8").startswith("count,mean,min,max\n")


def test_the_exit_code_says_whether_it_worked(folder):
    import re
    version, complaints, code = run(folder, "--version")
    cli_ver = re.sub(
        r"-(alpha|beta|rc)\.(\d+)$",
        lambda m: {"alpha": "a", "beta": "b", "rc": "rc"}[m[1]] + m[2],
        version.split()[1],
    )
    assert [version.split()[0], cli_ver] == ["skarve", skarve.__version__] and (complaints, code) == ("", 0)
    assert run(folder, "nothing") == ("", "Error: unknown command nothing; run skarve --help\n", 1)
    found, complaints, code = run(folder, "zonal-stats", "missing.gpkg", "raster.tif")
    assert found == "" and "missing.gpkg" in complaints and "Traceback" not in complaints and code == 1


def test_re_main_rejects_null_arguments():
    import ctypes
    from skarve.engine import load_library

    fn = load_library().re_main
    fn.argtypes, fn.restype = [ctypes.c_size_t, ctypes.POINTER(ctypes.c_char_p)], ctypes.c_int
    assert fn(1, None) == 1
    null_item = (ctypes.c_char_p * 1)(None)
    assert fn(1, null_item) == 1


def test_a_reader_may_stop_early(folder):
    process = start(folder, "session")
    process.stdout.close()
    process.stdout = None
    # This is more than a pipe holds, so the command ends before it has got everything.
    _, complaints = process.communicate('{"op": "stats"}\n' * 20_000, timeout=60)
    assert (complaints, process.returncode) == ("", 0)


@pytest.mark.skipif(os.name == "nt", reason="Windows has no signals")
def test_ctrl_c_ends_it_at_once(folder):
    process = start(folder, "serve")
    process.stdin.write('{"op": "stats"}\n')
    process.stdin.flush()
    assert json.loads(process.stdout.readline())["ok"]
    # It now waits for the next line, in the library.
    process.send_signal(signal.SIGINT)
    found, complaints = process.communicate(timeout=60)
    assert (found, complaints, process.returncode) == ("", "", -signal.SIGINT)


def test_the_package_loads_only_what_it_needs():
    code = "import sys, skarve; print(*(name for name in sys.modules if '.' not in name))"
    loaded = subprocess.run(
        [sys.executable, "-S", "-c", code], check=True, stdout=subprocess.PIPE, encoding="utf-8",
        env={**os.environ, "PYTHONPATH": str(Path(skarve.__file__).resolve().parents[1])},
    ).stdout.split()
    assert "skarve" in loaded
    assert not {"asyncio", "numpy", "pandas", "pyarrow", "geopandas", "pyproj", "ssl"} & set(loaded)


def test_first_query_without_optional_packages(folder, monkeypatch):
    for package in ("pandas", "geopandas", "numpy", "pyarrow", "shapely", "rasterio"):
        monkeypatch.setitem(sys.modules, package, None)

    def query(**options):
        return skarve.zonal_stats(folder / "zones é.geojson", folder / "raster.tif", STATS.split(","),
                                  include="name", crs="EPSG:32631", **options)

    with pytest.raises(ImportError, match='pip install pandas.*output="records"'):
        query()
    for i, (row, zone) in enumerate(zip(query(output="records"), ZONES, strict=True)):
        assert row.pop("name") == f"é {i}"
        assert row == pytest.approx(expected(*zone), rel=1e-9)


def test_missing_dependency_of_an_installed_package(tmp_path, monkeypatch):
    (tmp_path / "pandas.py").write_text("import missing_pandas_dependency\n", encoding="utf-8")
    monkeypatch.syspath_prepend(str(tmp_path))
    monkeypatch.delitem(sys.modules, "pandas", raising=False)
    with pytest.raises(ModuleNotFoundError) as failure:
        skarve.zonal_stats("zones.geojson", "raster.tif")
    assert failure.value.name == "missing_pandas_dependency"
