//! Pure-Rust geometry, WKB, WKT, GeoJSON, and CRS helpers for the DuckDB extension.

use anyhow::{Context, Result, anyhow, bail, ensure};
use geo_types::{Coord, Geometry, LineString, MultiPolygon, Polygon};
use raster_engine::Skarve;
use serde_json::{Value, json};
use wkb::writer::{WriteOptions, write_geometry};

/// Parse a 2D/3D/4D ISO WKB or EWKB `POINT` payload into `Option<(x, y)>`.
/// Returns `Ok(None)` for `POINT EMPTY` (NaN coordinates), and errors on non-Point types.
pub fn parse_wkb_point(bytes: &[u8]) -> Result<Option<(f64, f64)>> {
    ensure!(bytes.len() >= 5, "WKB point payload too short");
    let le = match bytes[0] {
        0 => false,
        1 => true,
        other => bail!("invalid WKB byte order tag {other}"),
    };
    let read_u32 = |off: usize| -> Result<u32> {
        ensure!(off + 4 <= bytes.len(), "truncated WKB header");
        let arr: [u8; 4] = bytes[off..off + 4].try_into().unwrap();
        Ok(if le {
            u32::from_le_bytes(arr)
        } else {
            u32::from_be_bytes(arr)
        })
    };
    let read_f64 = |off: usize| -> Result<f64> {
        ensure!(off + 8 <= bytes.len(), "truncated WKB coordinate");
        let arr: [u8; 8] = bytes[off..off + 8].try_into().unwrap();
        Ok(if le {
            f64::from_le_bytes(arr)
        } else {
            f64::from_be_bytes(arr)
        })
    };

    let raw_type = read_u32(1)?;
    let has_srid = (raw_type & 0x2000_0000) != 0;
    let base_type = (raw_type & 0x0FFF_FFFF) % 1000;
    ensure!(
        base_type == 1,
        "skarve_sample expects POINT geometry (got WKB type code {base_type})"
    );
    let coord_off = if has_srid { 9 } else { 5 };
    let x = read_f64(coord_off)?;
    let y = read_f64(coord_off + 8)?;
    if x.is_nan() && y.is_nan() {
        return Ok(None); // WKB POINT EMPTY
    }
    ensure!(
        x.is_finite() && y.is_finite(),
        "POINT geometry contains non-finite coordinates"
    );
    Ok(Some((x, y)))
}

/// Extract the 2D bounding-box midpoint `(mid_x, mid_y)` from any WKB Polygon/MultiPolygon
/// returned by `prepare_geometry` (used to recover an exact reprojected point coordinate).
pub fn wkb_polygon_bbox_midpoint(bytes: &[u8]) -> Result<Option<(f64, f64)>> {
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let gj = raster_engine::geometry::wkb_bytes_to_geojson(bytes, &cancel)?;
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    fn visit_coords(v: &Value, min_x: &mut f64, max_x: &mut f64, min_y: &mut f64, max_y: &mut f64) {
        if let Some(arr) = v.as_array() {
            if arr.len() >= 2 && arr[0].is_number() && arr[1].is_number() {
                if let (Some(x), Some(y)) = (arr[0].as_f64(), arr[1].as_f64()) {
                    if x.is_finite() && y.is_finite() {
                        *min_x = min_x.min(x);
                        *max_x = max_x.max(x);
                        *min_y = min_y.min(y);
                        *max_y = max_y.max(y);
                    }
                }
            } else {
                for item in arr {
                    visit_coords(item, min_x, max_x, min_y, max_y);
                }
            }
        }
    }

    if let Some(coords) = gj.get("coordinates") {
        visit_coords(coords, &mut min_x, &mut max_x, &mut min_y, &mut max_y);
    }
    if min_x.is_finite() && max_x.is_finite() && min_y.is_finite() && max_y.is_finite() {
        Ok(Some((0.5 * (min_x + max_x), 0.5 * (min_y + max_y))))
    } else {
        Ok(None)
    }
}

/// Convert a GeoJSON `Polygon` or `MultiPolygon` string (from `ZonalTable::geometry`)
/// into standard little-endian ISO WKB bytes for native DuckDB `GEOMETRY` columns.
pub fn geojson_str_to_wkb(gj_str: &str) -> Result<Vec<u8>> {
    let val: Value = serde_json::from_str(gj_str).context("invalid GeoJSON geometry")?;
    let gtype = val["type"]
        .as_str()
        .context("GeoJSON geometry missing 'type'")?;
    let coords = val
        .get("coordinates")
        .context("GeoJSON geometry missing 'coordinates'")?;

    let parse_ring = |ring_val: &Value| -> Result<LineString<f64>> {
        let pts = ring_val
            .as_array()
            .context("GeoJSON ring must be an array")?;
        let mut out = Vec::with_capacity(pts.len());
        for pt in pts {
            let pair = pt.as_array().context("GeoJSON point must be an array")?;
            ensure!(pair.len() >= 2, "GeoJSON point requires >= 2 coordinates");
            let x = pair[0].as_f64().context("non-numeric x coordinate")?;
            let y = pair[1].as_f64().context("non-numeric y coordinate")?;
            out.push(Coord { x, y });
        }
        Ok(LineString(out))
    };

    let parse_poly = |poly_val: &Value| -> Result<Polygon<f64>> {
        let rings = poly_val
            .as_array()
            .context("GeoJSON polygon must be an array of rings")?;
        if rings.is_empty() {
            return Ok(Polygon::new(LineString(Vec::new()), Vec::new()));
        }
        let exterior = parse_ring(&rings[0])?;
        let mut interiors = Vec::with_capacity(rings.len().saturating_sub(1));
        for r in &rings[1..] {
            interiors.push(parse_ring(r)?);
        }
        Ok(Polygon::new(exterior, interiors))
    };

    let geom: Geometry<f64> = match gtype {
        "Polygon" => Geometry::Polygon(parse_poly(coords)?),
        "MultiPolygon" => {
            let polys = coords
                .as_array()
                .context("GeoJSON MultiPolygon must be an array of polygons")?;
            let mut out = Vec::with_capacity(polys.len());
            for p in polys {
                out.push(parse_poly(p)?);
            }
            Geometry::MultiPolygon(MultiPolygon(out))
        }
        other => bail!("unsupported GeoJSON zone geometry type '{other}'"),
    };

    let mut buf = Vec::new();
    write_geometry(&mut buf, &geom, &WriteOptions::default())
        .map_err(|e| anyhow!("failed to encode WKB: {e}"))?;
    Ok(buf)
}

/// Parse a user-provided polygon filter string that may be either GeoJSON (`{...}`)
/// or WKT (`POLYGON (...)` / `MULTIPOLYGON (...)`) into a GeoJSON `serde_json::Value`.
pub fn parse_polygon_filter_str(raw: &str) -> Result<Value> {
    let trimmed = raw.trim();
    ensure!(!trimmed.is_empty(), "polygon filter must not be empty");
    if trimmed.starts_with('{') {
        return serde_json::from_str::<Value>(trimmed).context("invalid GeoJSON polygon filter");
    }
    wkt_polygon_to_geojson(trimmed)
}

fn wkt_polygon_to_geojson(wkt: &str) -> Result<Value> {
    let up = wkt.trim().to_ascii_uppercase();
    if up.starts_with("MULTIPOLYGON") {
        let rest = wkt.trim()[12..].trim();
        let inner = strip_outer_parens(rest)?;
        let poly_strs = split_top_level_groups(inner)?;
        let mut polys = Vec::with_capacity(poly_strs.len());
        for ps in poly_strs {
            polys.push(parse_wkt_rings(strip_outer_parens(ps.trim())?)?);
        }
        return Ok(json!({ "type": "MultiPolygon", "coordinates": polys }));
    }
    if up.starts_with("POLYGON") {
        let rest = wkt.trim()[7..].trim();
        let inner = strip_outer_parens(rest)?;
        let rings = parse_wkt_rings(inner)?;
        return Ok(json!({ "type": "Polygon", "coordinates": rings }));
    }
    bail!("polygon filter must be a GeoJSON object or WKT POLYGON / MULTIPOLYGON");
}

fn strip_outer_parens(s: &str) -> Result<&str> {
    let t = s.trim();
    ensure!(
        t.starts_with('(') && t.ends_with(')'),
        "malformed WKT parentheses"
    );
    Ok(&t[1..t.len() - 1])
}

fn split_top_level_groups(s: &str) -> Result<Vec<&str>> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = None;
    for (i, ch) in s.char_indices() {
        match ch {
            '(' => {
                if depth == 0 {
                    start = Some(i);
                }
                depth += 1;
            }
            ')' => {
                depth -= 1;
                ensure!(depth >= 0, "unbalanced WKT parentheses");
                if depth == 0 {
                    if let Some(st) = start.take() {
                        out.push(&s[st..=i]);
                    }
                }
            }
            _ => {}
        }
    }
    ensure!(depth == 0 && !out.is_empty(), "malformed WKT geometry");
    Ok(out)
}

fn parse_wkt_rings(inner: &str) -> Result<Vec<Vec<[f64; 2]>>> {
    let ring_groups = split_top_level_groups(inner)?;
    let mut rings = Vec::with_capacity(ring_groups.len());
    for rg in ring_groups {
        let coords_str = strip_outer_parens(rg)?;
        let mut pts = Vec::new();
        for tok in coords_str.split(',') {
            let nums: Vec<&str> = tok.split_whitespace().collect();
            ensure!(nums.len() >= 2, "invalid WKT coordinate pair '{tok}'");
            let x: f64 = nums[0]
                .parse()
                .with_context(|| format!("invalid WKT x '{}'", nums[0]))?;
            let y: f64 = nums[1]
                .parse()
                .with_context(|| format!("invalid WKT y '{}'", nums[1]))?;
            ensure!(x.is_finite() && y.is_finite(), "non-finite WKT coordinate");
            pts.push([x, y]);
        }
        ensure!(pts.len() >= 4, "WKT polygon ring needs at least 4 points");
        rings.push(pts);
    }
    Ok(rings)
}

/// Compare two CRS strings using Skarve's pure-Rust CRS engine (`compare_crs`).
pub fn crs_equal_pure_rust(a: &str, b: &str) -> Result<bool> {
    let na = normalize_crs_alias(a);
    let nb = normalize_crs_alias(b);
    if na.eq_ignore_ascii_case(&nb) {
        return Ok(true);
    }
    let mut engine = Skarve::new();
    let res = engine.request(json!({
        "op": "compare_crs",
        "from": na,
        "to": nb,
    }))?;
    Ok(res["same"].as_bool().unwrap_or(false))
}

/// Normalize a CRS string / WKT / PROJJSON via Skarve's pure-Rust `read_crs`.
pub fn crs_normalize_pure_rust(raw: &str) -> Result<String> {
    let aliased = normalize_crs_alias(raw);
    let mut engine = Skarve::new();
    let res = engine.request(json!({
        "op": "read_crs",
        "crs": aliased,
        "units": [],
    }))?;
    Ok(res["crs"].as_str().unwrap_or(&aliased).to_owned())
}

pub fn normalize_crs_alias(crs: &str) -> String {
    let t = crs.trim();
    if t.eq_ignore_ascii_case("OGC:CRS84") || t.eq_ignore_ascii_case("CRS84") {
        return "EPSG:4326".to_owned();
    }
    t.to_owned()
}

/// Fail-closed check that `geom_crs` and `explicit_crs` do not contradict each other.
pub fn crs_strings_conflict(a: &str, b: &str) -> bool {
    if let Ok(same) = crs_equal_pure_rust(a, b) {
        return !same;
    }
    // Fallback authority check when one definition is PROJJSON with an explicit `id`.
    let extract_auth = |s: &str| -> Option<String> {
        let v: Value = serde_json::from_str(s).ok()?;
        let id = v.get("id")?;
        let auth = id.get("authority")?.as_str()?;
        let code = id.get("code").and_then(|c| {
            c.as_str()
                .map(str::to_owned)
                .or_else(|| c.as_i64().map(|n| n.to_string()))
        })?;
        Some(normalize_crs_alias(&format!("{auth}:{code}")))
    };
    let aa = extract_auth(a).unwrap_or_else(|| normalize_crs_alias(a));
    let ab = extract_auth(b).unwrap_or_else(|| normalize_crs_alias(b));
    !aa.eq_ignore_ascii_case(&ab)
}
