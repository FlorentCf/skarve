"""Tests for external weights rasters, aligned & mixed raster stacks, competitor statistics
(`weighted_cv`, `class_weight`, `min_center_x`/`max_center_y`), GeoJSON & direct file outputs,
and `cleave_dataframe` without pyarrow."""

from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import sys
import threading
import warnings

import geopandas as gpd
import numpy as np
import pandas as pd
import pytest
import rasterio
from rasterio.transform import Affine
import shapely
import xarray as xr

import skarve
from skarve import EngineError, Skarve, zonal_stats

WIDTH, HEIGHT, NODATA = 48, 40, -9999.0
CRS = "EPSG:32631"
TRANSFORM = Affine(10.0, 0.0, 500_000.0, 0.0, -10.0, 6_000_000.0)


def _write_tif(path: Path, arrays: np.ndarray, *, crs=CRS, nodata=NODATA, transform=TRANSFORM, **opts) -> Path:
    if arrays.ndim == 2:
        arrays = arrays[np.newaxis, :, :]
    options = {"tiled": True, "blockxsize": 16, "blockysize": 16, "compress": "deflate", **opts}
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", rasterio.errors.NotGeoreferencedWarning)
        with rasterio.open(
            path,
            "w",
            driver="GTiff",
            width=arrays.shape[2],
            height=arrays.shape[1],
            count=arrays.shape[0],
            dtype=arrays.dtype,
            nodata=nodata,
            crs=crs,
            transform=transform,
            **options,
        ) as ds:
            ds.write(arrays)
    return path


def _make_zones() -> gpd.GeoDataFrame:
    def at(x: float, y: float):
        return 500_000.0 + 10.0 * x, 6_000_000.0 - 10.0 * y

    geoms = [
        shapely.box(*at(4, 14), *at(18, 4)),
        shapely.Point(at(24, 20)).buffer(75.0),
        shapely.box(*at(30, 36), *at(44, 24)),
        shapely.box(*at(100, 120), *at(110, 110)),  # disjoint empty zone
    ]
    return gpd.GeoDataFrame(
        {"name": ["north_box", "center_circle", "south_box", "outside"], "id": [1, 2, 3, 4]},
        geometry=geoms,
        crs=CRS,
    )


class _RangeServer(ThreadingHTTPServer):
    daemon_threads = True
    request_queue_size = 128


def _start_file_server(root: Path):
    class Handler(BaseHTTPRequestHandler):
        def log_message(self, format, *args):
            pass

        def _serve(self, head: bool):
            target = (root / self.path.lstrip("/")).resolve()
            if not target.is_file() or root.resolve() not in target.parents:
                self.send_error(404)
                return
            data = target.read_bytes()
            etag = f'"{target.stat().st_size}-{target.stat().st_mtime_ns}"'
            rng = self.headers.get("Range")
            if rng and rng.startswith("bytes="):
                start_s, end_s = rng[6:].split("-", 1)
                start = int(start_s)
                end = min(int(end_s) if end_s else len(data) - 1, len(data) - 1)
                chunk = data[start : end + 1]
                self.send_response(206)
                self.send_header("Content-Range", f"bytes {start}-{end}/{len(data)}")
                self.send_header("Content-Length", str(len(chunk)))
                self.send_header("ETag", etag)
                self.send_header("Accept-Ranges", "bytes")
                self.end_headers()
                if not head:
                    self.wfile.write(chunk)
            else:
                self.send_response(200)
                self.send_header("Content-Length", str(len(data)))
                self.send_header("ETag", etag)
                self.send_header("Accept-Ranges", "bytes")
                self.end_headers()
                if not head:
                    self.wfile.write(data)

        def do_HEAD(self):
            self._serve(True)

        def do_GET(self):
            self._serve(False)

    server = _RangeServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    return server, f"http://127.0.0.1:{server.server_port}"


@pytest.fixture(scope="module")
def fixtures(tmp_path_factory):
    root = tmp_path_factory.mktemp("zonal_sw")
    rng = np.random.default_rng(42)
    band1 = rng.normal(50.0, 12.0, (HEIGHT, WIDTH)).astype("f4").round(2)
    band2 = np.abs(rng.normal(20.0, 5.0, (HEIGHT, WIDTH))).astype("f4").round(2) + 1.0
    classes = (rng.integers(1, 5, size=(HEIGHT, WIDTH))).astype("f4")
    band1[rng.random((HEIGHT, WIDTH)) < 0.08] = NODATA
    band2[rng.random((HEIGHT, WIDTH)) < 0.05] = NODATA

    combined = _write_tif(root / "combined.tif", np.stack([band1, band2, classes]))
    val_tif = _write_tif(root / "values.tif", band1)
    cls_tif = _write_tif(root / "classes.tif", classes)
    w_tif = _write_tif(root / "weights.tif", np.stack([band2 * 0.5, band2]))

    # Shifted / cropped external weights raster covering cols [10..34), rows [8..32)
    w_sub = band2[8:32, 10:34].copy()
    shifted_transform = TRANSFORM * Affine.translation(10, 8)
    w_shifted = _write_tif(root / "weights_shifted.tif", w_sub, transform=shifted_transform)

    # Different-resolution raster (20m instead of 10m) for mixed-grid stack
    coarse = rng.uniform(0.0, 100.0, (HEIGHT // 2, WIDTH // 2)).astype("f4").round(2)
    coarse_transform = Affine(20.0, 0.0, 500_000.0, 0.0, -20.0, 6_000_000.0)
    coarse_tif = _write_tif(root / "coarse.tif", coarse, transform=coarse_transform)

    return {
        "root": root,
        "band1": band1,
        "band2": band2,
        "classes": classes,
        "combined": combined,
        "val_tif": val_tif,
        "cls_tif": cls_tif,
        "w_tif": w_tif,
        "w_shifted": w_shifted,
        "w_sub": w_sub,
        "coarse_tif": coarse_tif,
        "zones": _make_zones(),
    }


def test_external_weights_raster_matches_in_raster_band_and_supports_all_sources(fixtures):
    z = fixtures["zones"]
    wstats = [
        "weighted_sum",
        "weighted_mean",
        "weighted_stdev",
        "weighted_variance",
        "weighted_cv",
        "weighted_coefficient_of_variation",
        "weighted_median",
        "weighted_p75",
    ]
    ref = zonal_stats(z, fixtures["combined"], wstats, bands=[1], weights=2)

    # 1. External GeoTIFF file (weights_band=2 holds band2)
    from_tif = zonal_stats(z, fixtures["val_tif"], wstats, weights=fixtures["w_tif"], weights_band=2)
    pd.testing.assert_frame_equal(from_tif, ref, check_exact=False, rtol=1e-12, atol=1e-12)

    # Check weighted_cv == weighted_stdev / weighted_mean
    valid_rows = ref["weighted_mean"].notna()
    np.testing.assert_allclose(
        from_tif.loc[valid_rows, "weighted_cv"],
        from_tif.loc[valid_rows, "weighted_stdev"] / from_tif.loc[valid_rows, "weighted_mean"],
        rtol=1e-12,
    )
    np.testing.assert_allclose(
        from_tif.loc[valid_rows, "weighted_coefficient_of_variation"],
        from_tif.loc[valid_rows, "weighted_cv"],
        rtol=1e-15,
    )

    # 2. NumPy array weights inheriting value raster transform & CRS automatically
    from_np = zonal_stats(z, fixtures["val_tif"], wstats, weights=fixtures["band2"], nodata=NODATA)
    pd.testing.assert_frame_equal(from_np, ref, check_exact=False, rtol=1e-12, atol=1e-12)

    # 3. Open rasterio datasets for BOTH values and weights (multi-reader _MultiServer path)
    with rasterio.open(fixtures["val_tif"]) as vds, rasterio.open(fixtures["w_tif"]) as wds:
        from_rio = zonal_stats(z, vds, wstats, weights=wds, weights_band=2)
    pd.testing.assert_frame_equal(from_rio, ref, check_exact=False, rtol=1e-12, atol=1e-12)

    # 4. xarray.DataArray weights
    xs = 500_000.0 + 10.0 * (np.arange(WIDTH) + 0.5)
    ys = 6_000_000.0 - 10.0 * (np.arange(HEIGHT) + 0.5)
    da_v = xr.DataArray(fixtures["band1"], dims=("y", "x"), coords={"y": ys, "x": xs}, attrs={"_FillValue": NODATA})
    da_w = xr.DataArray(fixtures["band2"], dims=("y", "x"), coords={"y": ys, "x": xs}, attrs={"_FillValue": NODATA})
    from_xr = zonal_stats(z, da_v, wstats, raster_crs=CRS, weights=da_w)
    pd.testing.assert_frame_equal(from_xr, ref, check_exact=False, rtol=1e-12, atol=1e-12)

    # 5. Open Skarve Source handle as external weights
    with Skarve() as engine:
        src_v = engine.infuse(str(fixtures["val_tif"]))
        src_w = engine.infuse(str(fixtures["w_tif"]))
        from_src = zonal_stats(z, src_v, wstats, weights=src_w, weights_band=2)
    pd.testing.assert_frame_equal(from_src, ref, check_exact=False, rtol=1e-12, atol=1e-12)


def test_external_weights_shifted_extent_and_remote_http(fixtures):
    z = fixtures["zones"]
    # Compare shifted external weights against full-grid array where outside [8:32, 10:34] is NODATA
    padded = np.full((HEIGHT, WIDTH), NODATA, dtype="f4")
    padded[8:32, 10:34] = fixtures["w_sub"]
    expected = zonal_stats(
        z,
        fixtures["val_tif"],
        ["weighted_sum", "weighted_mean", "weighted_cv"],
        weights=padded,
        nodata=NODATA,
    )
    shifted = zonal_stats(
        z,
        fixtures["val_tif"],
        ["weighted_sum", "weighted_mean", "weighted_cv"],
        weights=fixtures["w_shifted"],
    )
    pd.testing.assert_frame_equal(shifted, expected, check_exact=False, rtol=1e-12, atol=1e-12)

    # Remote HTTP values + remote HTTP external weights
    server, base = _start_file_server(fixtures["root"])
    try:
        remote = zonal_stats(
            z,
            f"{base}/values.tif",
            ["weighted_sum", "weighted_mean", "weighted_cv"],
            weights=f"{base}/weights.tif",
            weights_band=2,
        )
        local = zonal_stats(
            z,
            fixtures["val_tif"],
            ["weighted_sum", "weighted_mean", "weighted_cv"],
            weights=fixtures["w_tif"],
            weights_band=2,
        )
        pd.testing.assert_frame_equal(remote, local, check_exact=False, rtol=1e-12, atol=1e-12)
    finally:
        server.shutdown()


def test_class_weight_and_extrema_center_coords_north_up_and_rotated(fixtures, tmp_path):
    z = fixtures["zones"]
    # class_weight with external weights raster
    cw_ext = zonal_stats(
        z,
        fixtures["cls_tif"],
        ["weights", "weighted_sum", "class_weight"],
        weights=fixtures["w_tif"],
        weights_band=2,
    )
    cw_band = zonal_stats(
        z,
        fixtures["combined"],
        ["weights", "weighted_sum", "class_weight"],
        bands=[3],
        weights=2,
    )
    pd.testing.assert_frame_equal(cw_ext, cw_band, check_exact=False, rtol=1e-12, atol=1e-12)
    # Sum of class_weight across classes == total weights; sum(c * class_weight_c) == weighted_sum
    cw_cols = [c for c in cw_ext.columns if c.startswith("class_weight_")]
    assert len(cw_cols) == 4
    np.testing.assert_allclose(cw_ext[cw_cols].sum(axis=1), cw_ext["weights"].fillna(0.0), rtol=1e-12)
    weighted_from_classes = sum(float(c.split("_")[-1]) * cw_ext[c] for c in cw_cols)
    np.testing.assert_allclose(weighted_from_classes, cw_ext["weighted_sum"].fillna(0.0), rtol=1e-12)

    # class_weight with ellipsoidal ground area weights == area (~14_000 / 0.9996^2 at UTM central meridian)
    cw_area = zonal_stats(z, fixtures["cls_tif"], ["area", "class_weight"], weights="area")
    cw_area_cols = [c for c in cw_area.columns if c.startswith("class_weight_")]
    assert len(cw_area_cols) == 4
    np.testing.assert_allclose(cw_area[cw_area_cols].sum(axis=1), cw_area["area"].fillna(0.0), rtol=1e-12)
    np.testing.assert_allclose(cw_area.loc[0, "area"], 14_000.0 / (0.9996 ** 2), rtol=1e-4)

    # Extrema center coordinates on a rotated grid with deterministic tie-breaking
    rot = Affine(10.0, 2.0, 500_000.0, 2.0, -10.0, 6_000_000.0)
    arr = np.full((6, 6), 5.0, dtype="f4")
    # Two tied minima at (row=1, col=3) and (row=2, col=1) -> smallest (row, col) = (1, 3) wins!
    arr[1, 3] = 1.0
    arr[2, 1] = 1.0
    # Two tied maxima at (row=3, col=2) and (row=3, col=4) -> smallest (row, col) = (3, 2) wins!
    arr[3, 2] = 99.0
    arr[3, 4] = 99.0
    rot_tif = _write_tif(tmp_path / "rotated.tif", arr, transform=rot, tiled=False)

    # Polygon covering the entire 6x6 rotated raster
    corners = [rot * (0, 0), rot * (6, 0), rot * (6, 6), rot * (0, 6)]
    poly = shapely.Polygon(corners)
    res = zonal_stats(
        [poly],
        rot_tif,
        ["min", "max", "min_center_x", "min_center_y", "max_center_x", "max_center_y"],
        crs=CRS,
    )
    min_x, min_y = rot * (3.5, 1.5)
    max_x, max_y = rot * (2.5, 3.5)
    assert res.loc[0, "min"] == 1.0
    assert res.loc[0, "max"] == 99.0
    np.testing.assert_allclose([res.loc[0, "min_center_x"], res.loc[0, "min_center_y"]], [min_x, min_y], rtol=1e-12)
    np.testing.assert_allclose([res.loc[0, "max_center_x"], res.loc[0, "max_center_y"]], [max_x, max_y], rtol=1e-12)


def test_raster_stacks_aligned_named_xarray_mixed_and_over_32_rasters(fixtures, tmp_path):
    z = fixtures["zones"]
    stats = ["count", "mean", "sum"]

    r_val = zonal_stats(z, fixtures["val_tif"], stats)
    r_cls = zonal_stats(z, fixtures["cls_tif"], stats)
    r_w = zonal_stats(z, fixtures["w_tif"], stats)
    r_coarse = zonal_stats(z, fixtures["coarse_tif"], stats)

    # 1. List of aligned files (uses parallel StackSource fast path)
    stacked_list = zonal_stats(z, [fixtures["val_tif"], fixtures["cls_tif"], fixtures["w_tif"]], stats)
    for col in stats:
        np.testing.assert_allclose(stacked_list[f"values_{col}"], r_val[col], rtol=1e-12, equal_nan=True)
        np.testing.assert_allclose(stacked_list[f"classes_{col}"], r_cls[col], rtol=1e-12, equal_nan=True)
        np.testing.assert_allclose(stacked_list[f"weights_band_1_{col}"], r_w[f"band_1_{col}"], rtol=1e-12, equal_nan=True)
        np.testing.assert_allclose(stacked_list[f"weights_band_2_{col}"], r_w[f"band_2_{col}"], rtol=1e-12, equal_nan=True)

    # 2. Named dict stack + mixed grid (aligned + coarse 20m raster) + per-item bands dict
    mixed = zonal_stats(
        z,
        {"v": fixtures["val_tif"], "w": fixtures["w_tif"], "c": fixtures["coarse_tif"]},
        ["mean"],
        bands={"w": 2},
    )
    assert list(mixed.columns) == ["v_mean", "w_mean", "c_mean"]
    np.testing.assert_allclose(mixed["v_mean"], r_val["mean"], rtol=1e-12, equal_nan=True)
    np.testing.assert_allclose(mixed["w_mean"], r_w["band_2_mean"], rtol=1e-12, equal_nan=True)
    np.testing.assert_allclose(mixed["c_mean"], r_coarse["mean"], rtol=1e-12, equal_nan=True)

    # 3. xarray.Dataset stack (2D + 3D spatial variables)
    xs = 500_000.0 + 10.0 * (np.arange(WIDTH) + 0.5)
    ys = 6_000_000.0 - 10.0 * (np.arange(HEIGHT) + 0.5)
    ds = xr.Dataset(
        {
            "elev": (("y", "x"), fixtures["band1"], {"_FillValue": NODATA}),
            "cls": (("y", "x"), fixtures["classes"], {"_FillValue": NODATA}),
            "meta_1d": (("x",), np.arange(WIDTH)),  # ignored non-spatial variable
        },
        coords={"y": ys, "x": xs},
    )
    from_ds = zonal_stats(z, ds, ["mean"], raster_crs=CRS)
    assert list(from_ds.columns) == ["elev_mean", "cls_mean"]
    np.testing.assert_allclose(from_ds["elev_mean"], r_val["mean"], rtol=1e-12, equal_nan=True)
    np.testing.assert_allclose(from_ds["cls_mean"], r_cls["mean"], rtol=1e-12, equal_nan=True)

    # 1D-only Dataset still fails with the documented message
    with pytest.raises(TypeError, match="choose one of its variables: a"):
        zonal_stats(z, xr.Dataset({"a": ("x", [1, 2])}))

    # 4. Open rasterio dataset stack (non-shared readers via _MultiServer)
    with rasterio.open(fixtures["val_tif"]) as ds1, rasterio.open(fixtures["cls_tif"]) as ds2:
        rio_stack = zonal_stats(z, {"a": ds1, "b": ds2}, ["mean"])
    np.testing.assert_allclose(rio_stack["a_mean"], r_val["mean"], rtol=1e-12, equal_nan=True)
    np.testing.assert_allclose(rio_stack["b_mean"], r_cls["mean"], rtol=1e-12, equal_nan=True)

    # 5. Stack > 32 rasters (36 NumPy arrays -> exercises incremental register_stack consume=True folding)
    many = {f"layer_{i}": (np.full((HEIGHT, WIDTH), float(i + 1), dtype="f4")) for i in range(36)}
    res_many = zonal_stats(z, many, ["mean"], transform=TRANSFORM, raster_crs=CRS)
    assert len(res_many.columns) == 36
    for i in range(36):
        np.testing.assert_allclose(res_many.loc[0, f"layer_{i}_mean"], float(i + 1), rtol=1e-12)


def test_geojson_and_direct_file_outputs(fixtures, tmp_path):
    z = fixtures["zones"]
    ref = zonal_stats(z, fixtures["val_tif"], ["count", "mean"], include=["name", "id"])

    # output="geojson" from GeoDataFrame
    fc = zonal_stats(z, fixtures["val_tif"], ["count", "mean"], include=["name", "id"], output="geojson")
    assert fc["type"] == "FeatureCollection"
    assert len(fc["features"]) == len(z)
    assert fc["features"][0]["properties"]["name"] == "north_box"
    assert fc["features"][0]["properties"]["id"] == 1
    assert fc["features"][0]["geometry"]["type"] == "Polygon"
    np.testing.assert_allclose(fc["features"][0]["properties"]["mean"], ref.loc[0, "mean"], rtol=1e-12)
    assert fc["features"][3]["properties"]["mean"] is None  # NaN -> None in GeoJSON

    # output="geojson" from plain GeoJSON FeatureCollection (zero GeoPandas needed for geometry!)
    raw_fc = json.loads(z.to_json())
    fc_from_json = zonal_stats(
        raw_fc, fixtures["val_tif"], ["count", "mean"], crs=CRS, include=["name"], output="geojson"
    )
    assert fc_from_json["type"] == "FeatureCollection"
    assert fc_from_json["features"][0]["properties"]["name"] == "north_box"
    np.testing.assert_allclose(fc_from_json["features"][0]["properties"]["mean"], ref.loc[0, "mean"], rtol=1e-12)

    # Direct file outputs: .csv, .parquet, .geoparquet, .geojson, .gpkg
    csv_out = tmp_path / "out.csv"
    ret_csv = zonal_stats(z, fixtures["val_tif"], ["count", "mean"], include=["name"], output=csv_out)
    assert ret_csv == csv_out
    df_csv = pd.read_csv(csv_out)
    assert list(df_csv.columns) == ["name", "count", "mean"]
    np.testing.assert_allclose(df_csv["mean"], ref["mean"], rtol=1e-12, equal_nan=True)

    pq_out = tmp_path / "out.parquet"
    zonal_stats(z, fixtures["val_tif"], ["count", "mean"], include=["name"], output=pq_out)
    # Open as binary stream: with GDAL from Homebrew on macOS, passing a path triggers pyarrow's
    # filesystem URI registry alongside GDAL's own libarrow.
    with open(pq_out, "rb") as fh:
        df_pq = pd.read_parquet(fh)
    assert list(df_pq.columns) == ["name", "count", "mean"]
    np.testing.assert_allclose(df_pq["mean"], ref["mean"], rtol=1e-12, equal_nan=True)

    gpq_out = tmp_path / "out.geoparquet"
    zonal_stats(z, fixtures["val_tif"], ["count", "mean"], include=["name"], output=gpq_out)
    with open(gpq_out, "rb") as fh:
        gdf_gpq = gpd.read_parquet(fh)
    assert "geometry" in gdf_gpq.columns
    np.testing.assert_allclose(gdf_gpq["mean"], ref["mean"], rtol=1e-12, equal_nan=True)

    gj_out = tmp_path / "out.geojson"
    zonal_stats(z, fixtures["val_tif"], ["count", "mean"], include=["name"], output=gj_out)
    gj_loaded = json.loads(gj_out.read_text(encoding="utf-8"))
    assert gj_loaded["type"] == "FeatureCollection"
    assert len(gj_loaded["features"]) == len(z)
    np.testing.assert_allclose(gj_loaded["features"][0]["properties"]["mean"], ref.loc[0, "mean"], rtol=1e-12)

    gpkg_out = tmp_path / "out.gpkg"
    zonal_stats(z, fixtures["val_tif"], ["count", "mean"], include=["name"], output=gpkg_out)
    gdf_gpkg = gpd.read_file(gpkg_out)
    assert len(gdf_gpkg) == len(z)
    np.testing.assert_allclose(gdf_gpkg["mean"], ref["mean"], rtol=1e-12, equal_nan=True)


def test_cleave_dataframe_runs_native_once_without_pyarrow(fixtures, monkeypatch):
    z = fixtures["zones"]
    monkeypatch.setitem(sys.modules, "pyarrow", None)
    arrow_calls = 0
    columns_calls = 0
    orig_arrow = Skarve.cleave_arrow
    orig_columns = Skarve.cleave_columns

    def spy_arrow(self, *args, **kwargs):
        nonlocal arrow_calls
        arrow_calls += 1
        return orig_arrow(self, *args, **kwargs)

    def spy_columns(self, *args, **kwargs):
        nonlocal columns_calls
        columns_calls += 1
        return orig_columns(self, *args, **kwargs)

    monkeypatch.setattr(Skarve, "cleave_arrow", spy_arrow)
    monkeypatch.setattr(Skarve, "cleave_columns", spy_columns)

    with Skarve() as engine:
        src = engine.infuse(str(fixtures["val_tif"]))
        job = {
            "crs": CRS,
            "zones": [
                {"id": f"z{i}", "version": "v1", "geometry": shapely.geometry.mapping(g)}
                for i, g in enumerate(z.geometry[:2])
            ],
            "slices": [{"id": "s0", "source": src.id}],
            "options": {"bands": [0], "statistics": ["sum", "mean"]},
        }
        df = engine.cleave_dataframe(job)
    assert arrow_calls == 0, "cleave_dataframe must not execute cleave_arrow before checking pyarrow"
    assert columns_calls == 1, "cleave_dataframe must fall back to cleave_columns exactly once"
    assert len(df) == 2
    assert set(["zone_id", "coverage_weighted_mean", "fractional_sum"]).issubset(df.columns)
