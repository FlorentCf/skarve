use super::*;
use crate::coverage::tests::Random;
use serde_json::{Value, json};
use std::{fs::File, io::Write};

const CANCEL: AtomicBool = AtomicBool::new(false);

/// The zones in a text with GeoJSON.
pub(crate) fn read_geojson(text: &str, include: &Include, form: Form) -> Result<Features> {
    let wanted = Wanted {
        path: "test",
        layer: None,
        include,
        values: true,
        form,
    };
    geojson::read(text, &wanted, 2, &CANCEL)
}

fn features(text: &str, include: &Include) -> Result<Features> {
    let found = read_geojson(text, include, Form::Short)?;
    // The same outlines, as they are in the text, and with everything that they have.
    let kept = read_geojson(text, include, Form::GeoJson)?.outlines;
    let whole = read_geojson(text, include, Form::Wkb)?.outlines;
    assert_eq!(kept.len(), found.outlines.len());
    assert_eq!(whole.len(), found.outlines.len());
    let read = |outlines: &Outlines, i| {
        let mut shape = Shape::default();
        let is_there = outlines.read(i, &mut shape, &CANCEL);
        (is_there.map_err(|e| e.to_string()), shape)
    };
    for i in 0..kept.len() {
        let in_text = kept.text(i).is_none_or(|outline| text.contains(outline));
        assert!(in_text, "outline {i} has changed");
        let shape = read(&found.outlines, i);
        assert_eq!(read(&kept, i), shape);
        assert_eq!(read(&whole, i), shape);
    }
    Ok(found)
}

fn features_of(text: &str) -> Result<Features> {
    features(text, &Include::Nothing)
}

fn square(x: f64) -> Value {
    json!({"type": "Polygon", "coordinates": [[[x, 0], [x + 1., 0], [x + 1., 1], [x, 1], [x, 0]]]})
}

/// The first x of each zone, or `None` if it is missing.
fn places(zones: &impl Zones) -> Vec<Option<f64>> {
    let mut shape = Shape::default();
    let place = |i| {
        let is_there = zones.read(i, &mut shape, &CANCEL).unwrap();
        is_there.then(|| shape.points[0].x)
    };
    (0..zones.len()).map(place).collect()
}

fn read_text(text: &str) -> Result<Shape> {
    let mut shape = Shape::default();
    shape.read_text(serde_json::from_str(text)?, &CANCEL)?;
    Ok(shape)
}

fn read_value(text: &str) -> Result<Shape> {
    Shape::from_value(&serde_json::from_str(text)?, &CANCEL)
}

/// A space, a new line, or nothing.
fn space(random: &mut Random) -> &'static str {
    ["", "", "", " ", "\r\n\t"][random.int(0, 4) as usize]
}

/// Write JSON with spaces wherever they are allowed.
fn write_loosely(value: &Value, random: &mut Random, out: &mut String) {
    out.push_str(space(random));
    match value {
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                out.push_str(if i > 0 { "," } else { "" });
                write_loosely(item, random, out);
            }
            out.push(']');
        }
        Value::Object(members) => {
            out.push('{');
            for (i, (name, item)) in members.iter().enumerate() {
                out.push_str(if i > 0 { "," } else { "" });
                out.push_str(&format!("{}:", json!(name)));
                write_loosely(item, random, out);
            }
            out.push('}');
        }
        _ => out.push_str(&value.to_string()),
    }
    out.push_str(space(random));
}

#[test]
fn outlines_are_the_same_with_and_without_parsing_them_first() {
    let mut random = Random(3);
    let mut number = {
        let mut random = Random(4);
        move || match random.int(0, 3) {
            0 => json!(random.int(-1000, 1000)),
            1 => json!(random.float(-1e-300, 1e-300)),
            2 => json!(random.float(0., 1e22)),
            _ => json!(random.float(-180., 180.)),
        }
    };
    for round in 0..300 {
        let mut ring = |random: &mut Random| {
            let dimensions = 2 + random.int(0, 2);
            let mut position = || (0..dimensions).map(|_| number()).collect::<Value>();
            let mut ring: Vec<Value> = (0..3 + random.int(0, 8)).map(|_| position()).collect();
            ring.push(ring[0].clone());
            Value::from(ring)
        };
        let mut polygon = |random: &mut Random| {
            (0..1 + random.int(0, 2))
                .map(|_| ring(random))
                .collect::<Value>()
        };
        let parts = 1 + random.int(0, 2);
        let parts: Value = (0..parts).map(|_| polygon(&mut random)).collect();
        let zone = match round % 3 {
            0 => json!({"type": "Polygon", "coordinates": parts[0]}),
            1 => json!({"type": "MultiPolygon", "coordinates": parts}),
            _ => json!({"type": "GeometryCollection", "geometries": [
                {"type": "Point", "coordinates": [1, 2]},
                {"type": "GeometryCollection", "geometries": [
                    {"type": "MultiPolygon", "coordinates": parts},
                ]},
                {"type": "Polygon", "coordinates": parts[0]},
            ]}),
        };
        let mut text = String::new();
        write_loosely(&zone, &mut random, &mut text);
        let shape = read_text(&text).unwrap();
        assert!(!shape.points.is_empty());
        assert_eq!(shape, read_value(&text).unwrap(), "{text}");
        // WKB in between changes nothing.
        let mut again = Shape::default();
        again.read_wkb(&shape.to_wkb(), &CANCEL).unwrap();
        assert_eq!(again, shape);
    }
    let wkb = json!({"type": "WKB", "hex": "010300000001000000040000000000000000000000000000000000\
        0000000000000000F03F0000000000000000000000000000F03F000000000000F03F00000000000000000000000000000000"});
    assert_eq!(read_text(&wkb.to_string()).unwrap().points.len(), 4);
}

#[test]
fn wrong_outlines_have_the_same_faults_with_and_without_parsing_them_first() {
    let ring = "[[0,0],[1,0],[1,1],[0,0]]";
    let faulty = [
        "5".into(),
        "[]".into(),
        "{}".into(),
        "\"Polygon\"".into(),
        r#"{"type": "Point", "coordinates": [0, 0]}"#.into(),
        r#"{"type": "Feature", "geometry": null}"#.into(),
        r#"{"type": "GeometryCollection"}"#.into(),
        r#"{"type": "Polygon"}"#.into(),
        r#"{"type": "Polygon", "coordinates": null}"#.into(),
        r#"{"type": "Polygon", "coordinates": 7}"#.into(),
        r#"{"type": "Polygon", "coordinates": [7]}"#.into(),
        r#"{"type": "Polygon", "coordinates": [[7, 7, 7, 7]]}"#.into(),
        r#"{"type": "Polygon", "coordinates": [[]]}"#.into(),
        r#"{"type": "Polygon", "coordinates": [[[0,0],[1,0],[0,0]]]}"#.into(),
        r#"{"type": "Polygon", "coordinates": [[[0,0],[1,0],[1,1],[0,1]]]}"#.into(),
        r#"{"type": "Polygon", "coordinates": [[[0,0],[1,null],[1,1],[0,0]]]}"#.into(),
        r#"{"type": "Polygon", "coordinates": [[[0,0],["1",2],[1,1],[0,0]]]}"#.into(),
        r#"{"type": "Polygon", "coordinates": [[[0,0],[[1],2],[1,1],[0,0]]]}"#.into(),
        r#"{"type": "Polygon", "coordinates": [[[0,0],[1],[1,1],[0,0]]]}"#.into(),
        r#"{"type": "Polygon", "coordinates": [[[0,0],[],[1,1],[0,0]]]}"#.into(),
        r#"{"type": "Polygon", "coordinates": [[[0,0],[1,2,3,4,5],[1,1],[0,0]]]}"#.into(),
        format!(r#"{{"type": "MultiPolygon", "coordinates": [[{ring}], 3]}}"#),
        format!(r#"{{"type": "Polygon", "coordinates": [{ring}, {{}}]}}"#),
    ];
    for text in faulty {
        let text: String = text;
        let fault = format!("{:#}", read_text(&text).unwrap_err());
        assert_eq!(
            fault,
            format!("{:#}", read_value(&text).unwrap_err()),
            "{text}"
        );
    }
    // The outline of a polygon in the place of one of several has two faults, and one is named.
    let shallow = format!(r#"{{"type": "MultiPolygon", "coordinates": [{ring}]}}"#);
    assert!(read_text(&shallow).is_err() && read_value(&shallow).is_err());
    // This number is too large for a value, which fails with another text.
    let huge = r#"{"type": "Polygon", "coordinates": [[[0,0],[1e999,0],[1,1],[0,0]]]}"#;
    assert_eq!(
        read_text(huge).unwrap_err().to_string(),
        "nonfinite coordinate"
    );
    // Heights can be missing.
    let height = r#"{"type": "Polygon", "coordinates": [[[0,0,null],[1,0,5],[1,1,-2e3,7],[0,0]]]}"#;
    assert_eq!(read_text(height).unwrap(), read_value(height).unwrap());
}

#[test]
fn geojson_can_have_many_forms() {
    let feature =
        |x: f64| json!({"type": "Feature", "geometry": square(x), "properties": {"x": x}});
    let nothing = json!({"type": "Feature", "geometry": null, "properties": null});
    let include = Include::These(vec!["x".into()]);
    let read = |text: String| {
        let found = features(&text, &include).unwrap();
        assert_eq!(found.columns.len(), 1);
        assert_eq!(found.columns[0].1.len(), found.outlines.len());
        places(&found.outlines)
    };
    let list = json!([feature(1.), nothing, feature(3.)]);
    let collection = json!({"type": "FeatureCollection", "features": list});
    let expected = [Some(1.), None, Some(3.)];
    assert_eq!(read(collection.to_string()), expected);
    assert_eq!(read(format!("\u{feff}\n{collection:#}\n")), expected);
    assert_eq!(read(list.to_string()), expected);
    assert_eq!(read(feature(1.).to_string()), [Some(1.)]);
    let line = |zone: &Value| format!("{zone}\n");
    assert_eq!(
        read(list.as_array().unwrap().iter().map(line).collect()),
        expected
    );
    let record = |zone: &Value| format!("\u{1e}{zone:#}\n");
    assert_eq!(
        read(list.as_array().unwrap().iter().map(record).collect()),
        expected
    );

    let nothing = Include::Nothing;
    let read = |text: String| places(&features(&text, &nothing).unwrap().outlines);
    assert_eq!(read(square(2.).to_string()), [Some(2.)]);
    assert_eq!(
        read(json!([square(2.), null, square(4.)]).to_string()),
        [Some(2.), None, Some(4.)]
    );
    assert_eq!(
        read(json!({"type": "FeatureCollection", "features": []}).to_string()),
        []
    );
    assert_eq!(read("null\n".into()), [None]);
    for (text, fault) in [
        ("", "there is nothing in it"),
        (
            "{\"type\": \"FeatureCollection\"}",
            "the collection has no features",
        ),
        ("{\"type\": \"FeatureCollection\", \"features\": [", "EOF"),
        ("PK\u{3}\u{4}", "expected value"),
    ] {
        let error = format!("{:#}", features(text, &nothing).unwrap_err());
        assert!(error.contains(fault), "{error}");
    }
}

#[test]
fn zones_keep_their_places_in_large_files() {
    let count = 3 * PIECE + 7;
    let zone = |i: usize| match i % 5 {
        0 => json!({"type": "Feature", "geometry": null, "properties": {"i": i}}),
        1 => json!({"type": "Feature", "geometry": {"type": "Point", "coordinates": [0, 0]}}),
        _ => json!({"type": "Feature", "geometry": square(i as f64), "properties": {"i": i}}),
    };
    let text = Value::from_iter((0..count).map(zone)).to_string();
    let found = features(&text, &Include::Everything).unwrap();
    assert_eq!(found.outlines.len(), count);
    assert_eq!(found.columns[0].0, "i");
    let mut shape = Shape::default();
    for i in 0..count {
        let read = found.outlines.read(i, &mut shape, &CANCEL);
        let value = found.columns[0].1.get(i);
        assert_eq!(value, (i % 5 != 1).then(|| i.to_string()).as_deref());
        match i % 5 {
            0 => assert!(!read.unwrap()),
            1 => assert!(
                read.unwrap_err()
                    .to_string()
                    .ends_with("a Point has no area")
            ),
            _ => assert_eq!((read.unwrap(), shape.points[0].x), (true, i as f64)),
        }
    }
}

#[test]
fn escaped_geometry_crs_overrides_the_collection() {
    let text = r#"{"type":"FeatureCollection","crs":"EPSG:4326","features":[
        {"type":"Feature","geometry":{"type":"Polygon","c\u0072s":"EPSG:32631","coordinates":[]}}
    ]}"#;
    assert_eq!(
        features_of(text).unwrap().crs.as_deref(),
        Some("EPSG:32631")
    );
    // Duplicate `"crs"` keys (including escaped) fail closed instead of silently dropping CRS.
    let dup = r#"{"type":"FeatureCollection","crs":"EPSG:4326","features":[
        {"type":"Feature","geometry":{"type":"Polygon","crs":"EPSG:32631","c\u0072s":"EPSG:32632","coordinates":[]}}
    ]}"#;
    assert!(features_of(dup).is_err());
}

#[test]
fn geojson_properties_can_start_and_change_order_in_later_pieces() {
    let mut lines = vec![r#"{"type":"Feature","geometry":null}"#; 9 * PIECE + 1];
    lines[PIECE - 1] = r#"{"type":"Feature","properties":{"a":1.50,"b":null}}"#;
    lines[PIECE] = r#"{"type":"Feature","properties":{"b":[1, 2],"\u0061":3,"late":4}}"#;
    lines[9 * PIECE] = r#"{"type":"Feature","properties":{"late":5,"a":6,"a":7}}"#;
    let list = format!("[{}]", lines.join(","));
    let collection = format!(r#"{{"type":"FeatureCollection","features":{list}}}"#);
    for text in [lines.join("\r\n"), collection, list] {
        let found = read_geojson(&text, &Include::Everything, Form::Short).unwrap();
        let names = found.columns.iter().map(|(name, _)| name.as_str());
        assert_eq!(names.collect::<Vec<_>>(), ["a", "b", "late"]);
        for (i, (_, column)) in found.columns.iter().enumerate() {
            let mut expected = vec![None; lines.len()];
            expected[PIECE - 1] = [Some("1.50"), None, None][i];
            expected[PIECE] = [Some("3"), Some("[1, 2]"), Some("4")][i];
            expected[9 * PIECE] = [Some("7"), None, Some("5")][i];
            assert_eq!(column.iter().collect::<Vec<_>>(), expected);
        }
    }
}

#[test]
fn geojson_array_boundaries_must_separate_whole_objects() {
    let zone = r#"{"type":"Feature","geometry":null,"properties":{"value":true}}"#;
    let count = 5 * PIECE;
    let prefix = format!("{zone},\r\n ").repeat(count);
    let read = |tail: &str| {
        let text =
            format!(r#"{{ "type" : "FeatureCollection", "features" : [ {prefix}{tail} ] }}"#);
        read_geojson(&text, &Include::Everything, Form::Short)
    };
    for value in [r#""a }, { b""#, r#"[{"first":1},{"last":2}]"#, "123.00"] {
        let last = zone.replace("true", value);
        let found = read(&last).unwrap();
        assert_eq!(found.outlines.len(), count + 1);
        assert_eq!(found.columns[0].1.get(count), Some(value));
    }
    // Neither a missing object nor non-JSON whitespace is a separator.
    for bad in ["", ",,", ",\u{a0}", "\u{1e},"] {
        assert!(read(&format!("{zone}{bad}{zone}")).is_err());
    }
    assert!(read("").is_err());
}

#[test]
fn geojson_lines_still_accept_collections_and_report_invalid_records() {
    let prefix = "{\"type\":\"Feature\",\"geometry\":null,\"properties\":{\"note\":\"a string with } and {\"}}\n".repeat(4 * PIECE);
    let read = |last: &str| {
        read_geojson(
            &format!("{prefix}{last}"),
            &Include::Everything,
            Form::Short,
        )
    };
    let collection = r#"{"type":"FeatureCollection","features":[null,null]}"#;
    assert_eq!(read(collection).unwrap().outlines.len(), 4 * PIECE + 2);
    let feature = r#"{"type":"Feature","properties":{"note":NaN}}"#;
    assert_eq!(read(feature).unwrap().columns[0].1.get(4 * PIECE), None);
    assert!(read(r#"{"type":"Feature","properties":{"note":}}"#).is_err());
    assert!(
        read(r#"{"type":"Topology"}"#)
            .unwrap_err()
            .is::<Unsupported>()
    );
}

#[test]
fn properties_stay_as_they_are() {
    let text = r#"[
        {"type": "Feature", "geometry": null, "properties": {"b": 1.50, "a": "x\ty\"é"}},
        {"type": "Feature", "geometry": null},
        {"type": "Feature", "geometry": null, "properties": {"c": {"d": [1, 2]}, "a": null, "b": 12345678901234567890}}
    ]"#;
    let read = |include: Include| {
        let found = features(text, &include).unwrap();
        let texts = |values: &JsonColumn| -> Vec<Option<String>> {
            values.iter().map(|v| v.map(str::to_owned)).collect()
        };
        let columns = found
            .columns
            .iter()
            .map(|(name, values)| (name.clone(), texts(values)));
        columns.collect::<Vec<_>>()
    };
    let some = |text: &str| Some(text.to_owned());
    let a = ("a".to_owned(), vec![some(r#""x\ty\"é""#), None, None]);
    let b = (
        "b".to_owned(),
        vec![some("1.50"), None, some("12345678901234567890")],
    );
    let c = ("c".to_owned(), vec![None, None, some(r#"{"d": [1, 2]}"#)]);
    assert_eq!(read(Include::Everything), [b.clone(), a.clone(), c.clone()]);
    let names = |names: &[&str]| Include::These(names.iter().map(|&name| name.into()).collect());
    assert_eq!(read(names(&["c", "a", "c"])), [c, a]);
    assert_eq!(read(Include::Nothing), []);
    let error = features(text, &names(&["a", "e"])).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the zones have no column e; there are b, a, c"
    );
}

#[test]
fn nan_in_geojson_is_a_missing_value() {
    let text = r#"[
        {"type": "Feature", "geometry": null, "properties": {"NaN": NaN, "b": "NaN, -Infinity \\", "c": [1, -Infinity]}},
        {"type": "Feature", "geometry": null, "properties": {"NaN": -1, "b": "\"NaN", "c": Infinity}}
    ]"#;
    let read = |text: &str| read_geojson(text, &Include::Everything, Form::Short);
    let found = read(text).unwrap();
    let values = found.columns.iter();
    let values = values.map(|(name, values)| (&name[..], values.iter().collect::<Vec<_>>()));
    let expected = [
        ("NaN", vec![None, Some("-1")]),
        (
            "b",
            vec![Some(r#""NaN, -Infinity \\""#), Some(r#""\"NaN""#)],
        ),
        ("c", vec![Some("[1, null]"), None]),
    ];
    assert_eq!(values.collect::<Vec<_>>(), expected);
    // Other mistakes stay mistakes, and each cut of the text ends in an error.
    for end in 1..text.len() {
        assert!(read(&text[..end]).is_err());
    }
    let nowhere = r#"{"type": "Polygon", "coordinates": [[[0, 0], [NaN, 0], [1, 1], [0, 0]]]}"#;
    let zones = read(nowhere).unwrap().outlines;
    assert!(zones.read(0, &mut Shape::default(), &CANCEL).is_err());
}

#[test]
fn geojson_can_name_its_crs() {
    let read = |crs: Value| {
        let mut both = [json!([]), json!([square(0.), null])].map(|features| {
            let text = json!({"type": "FeatureCollection", "crs": crs, "features": features});
            let found = features_of(&text.to_string()).unwrap();
            let is_known = found.crs.is_some() || crs.is_null();
            let implied = is_known.then_some(LONGITUDE_LATITUDE);
            assert_eq!(found.implied_crs, implied);
            assert_eq!(found.warnings.is_empty(), is_known);
            found.crs
        });
        assert_eq!(both[0], both[1]);
        both[0].take()
    };
    let named = |name: &str| json!({"type": "name", "properties": {"name": name}});
    let name = "urn:ogc:def:crs:EPSG::32631";
    assert_eq!(read(named(name)).as_deref(), Some(name));
    assert_eq!(read(json!("EPSG:32631")).as_deref(), Some("EPSG:32631"));
    let old = json!({"type": "OGC", "properties": {"urn": name}});
    assert_eq!(read(old).as_deref(), Some(name));
    for (kind, code, expected) in [
        ("EPSG", json!(32631), "EPSG:32631"),
        ("epsg", json!("32631"), "EPSG:32631"),
    ] {
        let coded = json!({"type": kind, "properties": {"code": code}});
        assert_eq!(read(coded).as_deref(), Some(expected));
    }
    assert_eq!(read(Value::Null), None);
    for unknown in [
        json!({"type": "link", "properties": {"href": "there"}}),
        json!({"type": "ESRI", "properties": {"code": 54009}}),
        named(""),
        json!({}),
    ] {
        assert_eq!(read(unknown), None);
    }
}

#[test]
fn all_zones_of_a_file_need_the_same_crs() {
    let named = |code: u32| {
        let name = format!("EPSG:{code}");
        json!({"type": "name", "properties": {"name": name}})
    };
    // As PostGIS writes it, unless it is EPSG:4326.
    let geometry = |x: f64, code: Option<u32>| {
        let mut zone = square(x);
        if let Some(code) = code {
            zone["crs"] = named(code);
        }
        zone
    };
    let feature = |geometry: Value| json!({"type": "Feature", "geometry": geometry});
    let collection = |code: Option<u32>, zones: Vec<Value>| {
        let mut all = json!({"type": "FeatureCollection", "features": zones});
        if let Some(code) = code {
            all["crs"] = named(code);
        }
        all
    };
    let read = |all: &[Value]| {
        let lines: Vec<String> = all.iter().map(Value::to_string).collect();
        features_of(&lines.join("\n")).map(|found| found.crs)
    };
    let zones = |codes: &[Option<u32>]| -> Vec<Value> {
        let zones = codes.iter().enumerate();
        zones.map(|(i, code)| geometry(i as f64, *code)).collect()
    };
    let utm = Some("EPSG:32631".to_owned());
    let same = zones(&[Some(32631); 3]);
    assert_eq!(read(&same).unwrap(), utm);
    let features: Vec<Value> = same.iter().cloned().map(feature).collect();
    assert_eq!(read(&features).unwrap(), utm);
    assert_eq!(read(&[collection(None, features.clone())]).unwrap(), utm);
    assert_eq!(read(&[Value::from(same)]).unwrap(), utm);
    // Zones without outlines are nowhere.
    let missing = vec![Value::Null, feature(Value::Null), features[0].clone()];
    assert_eq!(read(&missing).unwrap(), utm);
    // What a geometry says about itself counts more than what others say about it.
    let whole = collection(Some(4326), features.clone());
    assert_eq!(read(&[whole]).unwrap(), utm);
    let mut own = feature(geometry(0., None));
    own["crs"] = named(32631);
    assert_eq!(read(&[collection(Some(32632), vec![own])]).unwrap(), utm);
    // Those that say nothing have the CRS of their collection.
    let some = collection(Some(32631), zones(&[None, Some(32631)]));
    assert_eq!(read(&[some.clone()]).unwrap(), utm);

    let error = |all: &[Value]| read(all).unwrap_err().to_string();
    let expected = "zone 0 is in EPSG:32631, but zone 1 is in EPSG:32632";
    assert_eq!(error(&zones(&[Some(32631), Some(32632)])), expected);
    let other = collection(Some(32632), zones(&[None]));
    let expected = "zone 0 is in EPSG:32631, but zone 2 is in EPSG:32632";
    assert_eq!(error(&[some, other]), expected);
    // The standard says which one is meant without a name.
    let expected = "zone 0 is in EPSG:32631, but zone 2 names no CRS";
    assert_eq!(error(&zones(&[Some(32631), Some(32631), None])), expected);
    assert_eq!(read(&zones(&[None, Some(4326)])).unwrap(), None);
    // They can be far from each other.
    let mut many = vec![Some(32631); 3 * PIECE];
    many[2 * PIECE + 5] = Some(4326);
    let expected = format!(
        "zone 0 is in EPSG:32631, but zone {} is in EPSG:4326",
        2 * PIECE + 5
    );
    assert_eq!(error(&zones(&many)), expected);
}

#[test]
fn files_are_known_by_their_names() {
    let folder = tempfile::tempdir().unwrap();
    let read = |name: &str, contents: &[u8], include: &Include| {
        let path = folder.path().join(name);
        File::create(&path).unwrap().write_all(contents).unwrap();
        let wanted = Wanted {
            path: path.to_str().unwrap(),
            layer: None,
            include,
            values: true,
            form: Form::Short,
        };
        super::read(&wanted, 1, &CANCEL)
    };
    let zone = square(5.);
    let text = zone.to_string();
    for name in [
        "a.geojson",
        "a.JSON",
        "a.geojsonl",
        "a.geojsons",
        "a.ndjson",
        "a.jsonl",
    ] {
        let found = read(name, text.as_bytes(), &Include::Nothing).unwrap();
        assert_eq!(places(&found.outlines), [Some(5.)]);
    }
    let wkb = Shape::from_value(&zone, &CANCEL).unwrap().to_wkb();
    let found = read("a.wkb", &wkb, &Include::Nothing).unwrap();
    assert_eq!(
        (places(&found.outlines), found.implied_crs),
        (vec![Some(5.)], None)
    );

    let error = |name: &str, contents: &[u8], include| {
        format!("{:#}", read(name, contents, include).unwrap_err())
    };
    let none = read("b.wkb", &wkb, &Include::Everything).unwrap();
    assert!(none.columns.is_empty());
    let one = Include::These(vec!["x".into()]);
    assert!(error("b.wkb", &wkb, &one).ends_with("the zones have no column x, and no others"));
    assert!(error("b.geojson", b"\xff\xfe", &Include::Nothing).contains("not text in UTF-8"));
    for (name, message) in [
        ("b.gpkg", "it is not an SQLite file"),
        ("b.shp", "the file ends too early"),
        ("b.fgb", "it is not a FlatGeobuf file of version 3"),
        ("b.zip", "it is not a ZIP file, or it ends too early"),
        ("b.geojson.gz", "unexpected end of file"),
    ] {
        let other = error(name, b"nothing", &Include::Nothing);
        assert!(other.contains("cannot read zones from"), "{other}");
        assert!(other.ends_with(message), "{other}");
    }
    for name in ["c.wkb", "c.geojson"] {
        let other = error(name, b"", &Include::Nothing);
        assert!(other.ends_with("there is nothing in it"), "{other}");
    }
    let other = error("b.gml", b"nothing", &Include::Nothing);
    assert!(other.contains("cannot read zones from"), "{other}");
    #[cfg(not(feature = "gdal"))]
    assert!(other.contains("ogr2ogr zones.gpkg zones.gml"), "{other}");
}

#[test]
fn bindings_ask_for_zones_in_json() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("zones.geojson");
    let zones = json!({"type": "FeatureCollection", "features": [
        {"type": "Feature", "geometry": square(1.), "properties": {"name": "a", "n": 0.1}},
        {"type": "Feature", "geometry": null, "properties": {"name": null}},
        {"type": "Feature", "geometry": {"type": "Point", "coordinates": [1, 2]}, "properties": null},
    ]});
    std::fs::write(&path, zones.to_string()).unwrap();
    let ask = |mut request: Value| {
        request["path"] = json!(path);
        request::run(&request.to_string(), &CANCEL).map(|(answer, outlines)| {
            let answer: Value = serde_json::from_str(&answer).unwrap();
            assert_eq!(answer["rows"], json!(outlines.len()));
            assert_eq!(answer["warnings"], json!([]));
            assert_eq!(
                [&answer["crs"], &answer["implied_crs"]],
                [&Value::Null, &json!("EPSG:4326")]
            );
            (answer["columns"].clone(), outlines)
        })
    };
    let name = json!({"name": "name", "values": ["a", null, null]});
    let n = json!({"name": "n", "values": [0.1, null, null]});
    for (request, columns) in [
        (json!({}), json!([])),
        (
            json!({"include": false, "threads": 1, "layer": null}),
            json!([]),
        ),
        (json!({"include": ["n"]}), json!([n])),
        (
            json!({"include": true, "geometries": "geojson"}),
            json!([n, name]),
        ),
        (json!({"geometries": "wkb"}), json!([])),
    ] {
        let are_kept = request["geometries"] == json!("geojson");
        let is_whole = request["geometries"] == json!("wkb");
        let (found, outlines) = ask(request).unwrap();
        assert_eq!(found, columns);
        assert_eq!(outlines.text(0).is_some(), are_kept);
        // This one has a fault that is only found when the zones are measured.
        let point = Some(r#"{"coordinates":[1,2],"type":"Point"}"#).filter(|_| !is_whole);
        assert_eq!(outlines.text(2), point);
        let mut shape = Shape::default();
        let is_there = [0, 1].map(|i| outlines.read(i, &mut shape, &CANCEL).unwrap());
        assert_eq!(is_there, [true, false]);
        assert!(outlines.read(2, &mut shape, &CANCEL).is_err());
        // In the form in which they are given away, nothing is lost.
        let texts = [0, 1, 2].map(|i| outlines.0.get(i).to_vec());
        let (bytes, offsets) = outlines.joined();
        let pieces = offsets
            .windows(2)
            .map(|ends| &bytes[ends[0] as usize..ends[1] as usize]);
        assert!(pieces.eq(texts.iter()));
    }
    for (request, message) in [
        (
            json!({"include": ["q"]}),
            "the zones have no column q; there are n, name",
        ),
        (
            json!({"include": 3}),
            "`include` is true, false, or a list of names",
        ),
        (
            json!({"geometries": "wkt"}),
            "unknown variant `wkt`, expected one of `short`, `wkb`, `geojson`",
        ),
        (json!({"layer": "a"}), "GeoJSON has no layers"),
        (json!({"properties": true}), "unknown field `properties`"),
    ] {
        let error = format!("{:#}", ask(request).err().unwrap());
        assert!(error.contains(message), "{error}");
    }
    let error = request::run(r#"{"path": "-"}"#, &CANCEL).err().unwrap();
    assert!(error.to_string().contains("only for the command line"));
}

#[test]
fn parallel_geojson_matches_single_thread_across_chunks_and_formats() {
    let read_t = |text: &str, include: &Include, form: Form, threads: usize| {
        let wanted = Wanted {
            path: "test",
            layer: None,
            include,
            values: true,
            form,
        };
        geojson::read(text, &wanted, threads, &CANCEL).unwrap()
    };

    // Build > 350 KiB of features so parallel chunking triggers for both arrays and NDJSON,
    // including:
    // - late-appearing properties (`mid` at zone 400, `late` at zone 900)
    // - adversarial string filled with fake `},{"type":"Feature",...}` across split boundaries
    // - escaped quotes, backslashes, UTF-16 surrogate pairs, multibyte UTF-8
    // - reordered keys (`properties` before `type`, `coordinates` before `type`)
    // - edge-case IEEE-754 floats (negative zero, 15/16-digit mantissas, tiny fractions, exponents)
    let fake_chunk =
        r#"},{"type":"Feature","geometry":null,"properties":{"fake":1}},{"type":"Feature"#;
    let adversarial_blob = fake_chunk.repeat(1200);
    let mut items: Vec<String> = Vec::with_capacity(1200);
    for i in 0..1200_usize {
        let x = match i % 8 {
            0 => "-0.0".to_owned(),
            1 => "0.000000123456789012345".to_owned(),
            2 => "1234567890123456.5".to_owned(),
            3 => "1e-18".to_owned(),
            4 => "999999999999999".to_owned(),
            _ => format!("{:.6}", (i as f64) * 0.012345 - 10.5),
        };
        let geom = if i % 17 == 0 {
            "null".to_owned()
        } else if i % 11 == 0 {
            // Reordered `"coordinates"` before `"type"` with 3D Z height.
            format!(
                r#"{{"coordinates":[[[{x},0,10.5],[1,0,10.5],[1,1,10.5],[{x},0,10.5]]] ,"type":"Polygon"}}"#
            )
        } else {
            format!(r#"{{"type":"Polygon","coordinates":[[[{x},0],[1,0],[1,1],[{x},0]]]}}"#)
        };
        let mut props = format!(
            r##""id":{i},"label":"Zone \"#{i}\" \\ \u00e9 \uD83D\uDE00 — ok","nested":{{"a":[{i},true,null]}}"##
        );
        if i == 350 {
            props.push_str(&format!(r#","trap":{}"#, json!(adversarial_blob)));
        }
        if i >= 400 && i % 3 == 0 {
            props.push_str(&format!(r#","mid":"m{i}""#));
        }
        if i >= 900 && i % 5 == 0 {
            props.push_str(&format!(r#","late":{i}"#));
        }
        let item = if i % 13 == 0 {
            // Reordered `"properties"` before `"type"`.
            format!(r#"{{"properties":{{{props}}},"type":"Feature","geometry":{geom}}}"#)
        } else {
            format!(r#"{{"type":"Feature","geometry":{geom},"properties":{{{props}}}}}"#)
        };
        items.push(item);
    }

    // Trailing `"crs"` AFTER `"features"` on a > 350 KiB FeatureCollection.
    let fc = format!(
        r#"{{"type":"FeatureCollection","features":[{}],"crs":{{"type":"name","properties":{{"name":"EPSG:32631"}}}}}}"#,
        items.join(",")
    );
    let array = format!("[{}]", items.join(","));
    let ndjson = format!("{}\n", items.join("\n"));
    // GeoJSONSeq with pretty-printed multi-line features (contains internal `\n{` false-split traps).
    let seq: String = items
        .iter()
        .enumerate()
        .map(|(i, raw)| {
            if i % 20 == 0 {
                let val: Value = serde_json::from_str(raw).unwrap();
                format!("\u{1e}{val:#}\n")
            } else {
                format!("\u{1e}{raw}\n")
            }
        })
        .collect();

    let assert_same = |a: &Features, b: &Features, label: &str| {
        assert_eq!(a.crs, b.crs, "{label}: crs");
        assert_eq!(a.implied_crs, b.implied_crs, "{label}: implied_crs");
        assert_eq!(a.warnings, b.warnings, "{label}: warnings");
        assert_eq!(a.outlines.len(), b.outlines.len(), "{label}: rows");
        assert_eq!(a.columns.len(), b.columns.len(), "{label}: col count");
        for (ca, cb) in a.columns.iter().zip(&b.columns) {
            assert_eq!(ca.0, cb.0, "{label}: col name order");
            assert_eq!(
                ca.1.iter().collect::<Vec<_>>(),
                cb.1.iter().collect::<Vec<_>>(),
                "{label}: col {}",
                ca.0
            );
        }
        for i in 0..a.outlines.len() {
            assert_eq!(
                a.outlines.0.get(i),
                b.outlines.0.get(i),
                "{label}: outline {i}"
            );
        }
    };

    for (name, text, expected_crs) in [
        ("fc_trailing_crs", fc.as_str(), Some("EPSG:32631")),
        ("array", array.as_str(), None),
        ("ndjson", ndjson.as_str(), None),
        ("geojsonseq_multiline", seq.as_str(), None),
    ] {
        for include in [
            Include::Everything,
            Include::These(vec!["late".into(), "id".into(), "trap".into()]),
            Include::Nothing,
        ] {
            for form in [Form::Short, Form::Wkb, Form::GeoJson] {
                let single = read_t(text, &include, form, 1);
                assert_eq!(single.crs.as_deref(), expected_crs, "{name}");
                assert_eq!(single.outlines.len(), 1200, "{name}");
                if matches!(include, Include::Everything) {
                    let names: Vec<&str> = single.columns.iter().map(|(n, _)| n.as_str()).collect();
                    assert_eq!(
                        names,
                        ["id", "label", "nested", "trap", "mid", "late"],
                        "{name}"
                    );
                }
                for threads in [2, 4] {
                    let par = read_t(text, &include, form, threads);
                    assert_same(
                        &single,
                        &par,
                        &format!("{name} {include:?} {form:?} t={threads}"),
                    );
                }
            }
        }
    }
}

#[test]
fn parallel_geojson_rejects_malformed_json_and_handles_large_nan() {
    let read_par = |text: &str, include: &Include| {
        let wanted = Wanted {
            path: "test",
            layer: None,
            include,
            values: true,
            form: Form::Short,
        };
        geojson::read(text, &wanted, 4, &CANCEL)
    };

    let feat = r#"{"type":"Feature","geometry":{"type":"Polygon","coordinates":[[[0,0],[1,0],[1,1],[0,0]]]},"properties":{"v":1,"s":"abcdefghij"}}"#;
    let many: Vec<&str> = std::iter::repeat_n(feat, 1600).collect(); // > 200 KiB
    let body = many.join(",");

    let bad_inputs = [
        format!(r#"{{"type":"FeatureCollection","features":[{body},]}}"#),
        format!(r#"{{"type":"FeatureCollection","features":[,{body}]}}"#),
        format!(r#"{{"type":"FeatureCollection","features":[{feat},,{body}]}}"#),
        format!(r#"{{"type":"FeatureCollection","features":[{body} {feat}]}}"#),
        format!(r#"{{"type":"FeatureCollection","features":[{body}"#),
        format!(
            r#"{{"type":"FeatureCollection","features":[{body},{{"type":"Feature","geometry":null,"properties":{{"s":"bad\xescape"}}}}]}}"#
        ),
        format!(
            r#"{{"type":"FeatureCollection","features":[{body},{{"type":"Feature","geometry":null,"properties":{{"s":"lone\uD800"}}}}]}}"#
        ),
        format!(
            r#"{{"type":"FeatureCollection","features":[{body},{{"type":"Feature","geometry":null,"properties":{{"s":"lone\uDC00"}}}}]}}"#
        ),
        format!(
            r#"{{"type":"FeatureCollection","features":[{body},{{"type":"Feature","geometry":null,"properties":{{"s":"pair\uD800\u0041"}}}}]}}"#
        ),
        format!(
            "{{\"type\":\"FeatureCollection\",\"features\":[{body},{{\"type\":\"Feature\",\"geometry\":null,\"properties\":{{\"s\":\"ctrl\x07char\"}}}}]}}"
        ),
        format!(r#"{{"features":123,"type":"FeatureCollection"}}"#),
    ];
    for (idx, bad) in bad_inputs.iter().enumerate() {
        assert!(
            read_par(bad, &Include::Everything).is_err(),
            "malformed case {idx} unexpectedly succeeded"
        );
    }

    // Large parallel FeatureCollection & NDJSON with NaN / -Infinity in a late chunk.
    let nan_feat =
        r#"{"type":"Feature","geometry":null,"properties":{"v":NaN,"s":"ok","z":-Infinity}}"#;
    let fc_nan = format!(r#"{{"type":"FeatureCollection","features":[{body},{nan_feat}]}}"#);
    let found = read_par(&fc_nan, &Include::Everything).unwrap();
    assert_eq!(found.outlines.len(), 1601);
    assert_eq!(found.columns[0].1.get(1600), None);
    assert_eq!(found.columns[2].0, "z");
    assert_eq!(found.columns[2].1.get(1600), None);

    let nd_nan = format!("{}\n{nan_feat}\n", many.join("\n"));
    let found_nd = read_par(&nd_nan, &Include::Everything).unwrap();
    assert_eq!(found_nd.outlines.len(), 1601);
    assert_eq!(found_nd.columns[0].1.get(1600), None);
    assert_eq!(found_nd.columns[2].1.get(1600), None);
}

/// Little-endian WKB, or big-endian. `flags` says which numbers a point has besides x and y.
fn wkb(kind: u32, is_little: bool, body: &dyn Fn(&mut Vec<u8>)) -> Vec<u8> {
    let mut out = vec![u8::from(is_little)];
    add_number(&mut out, kind, is_little);
    body(&mut out);
    out
}

fn add_number(out: &mut Vec<u8>, number: u32, is_little: bool) {
    out.extend(match is_little {
        true => number.to_le_bytes(),
        false => number.to_be_bytes(),
    });
}

fn add_points(out: &mut Vec<u8>, points: &[f64], is_little: bool) {
    let bytes = |value: &f64| match is_little {
        true => value.to_le_bytes(),
        false => value.to_be_bytes(),
    };
    out.extend(points.iter().flat_map(bytes));
}

#[test]
fn wkb_becomes_geojson_with_exactly_the_same_numbers() {
    let to_geojson = |bytes: &[u8]| {
        let mut out = Vec::new();
        wkb::to_geojson(bytes, &mut out).map(|()| String::from_utf8(out).unwrap())
    };
    for is_little in [true, false] {
        let number = |out: &mut Vec<u8>, count| add_number(out, count, is_little);
        let points = |out: &mut Vec<u8>, points: &[f64]| add_points(out, points, is_little);
        // Types of PostGIS and of ISO, with a height, another value, or both.
        for (kind, point, expected) in [
            (1, &[0.1, -2.][..], "[0.1,-2]"),
            (1001, &[1., 2., 3.5], "[1,2,3.5]"),
            (2001, &[1., 2., 9.], "[1,2]"),
            (3001, &[1., 2., 3., 9.], "[1,2,3]"),
            (0x8000_0001, &[1., 2., 1e300], "[1,2,1e300]"),
            (0x4000_0001, &[1., 2., 9.], "[1,2]"),
            (0xc000_0001, &[1., 2., f64::NAN, 9.], "[1,2]"),
            (1, &[f64::NAN, f64::NAN], "[]"),
        ] {
            let bytes = wkb(kind, is_little, &|out| points(out, point));
            let expected = format!(r#"{{"type":"Point","coordinates":{expected}}}"#);
            assert_eq!(to_geojson(&bytes).unwrap(), expected);
        }
        // One that names its CRS, which is not needed.
        let named = wkb(0x2000_0002, is_little, &|out| {
            number(out, 4326);
            number(out, 2);
            points(out, &[1., 2., 3., 4.]);
        });
        let line = r#"{"type":"LineString","coordinates":[[1,2],[3,4]]}"#;
        assert_eq!(to_geojson(&named).unwrap(), line);
        let polygon = wkb(3, is_little, &|out| {
            number(out, 1);
            number(out, 4);
            points(out, &[0., 0., 1., 0., 1., 1., 0., 0.]);
        });
        let member = |out: &mut Vec<u8>, bytes: &[u8]| out.extend(bytes);
        let many = wkb(6, is_little, &|out| {
            number(out, 2);
            member(out, &polygon);
            member(out, &polygon);
        });
        let all = wkb(7, is_little, &|out| {
            number(out, 3);
            member(out, &many);
            member(out, &named);
            member(out, &wkb(7, is_little, &|out| number(out, 0)));
        });
        let ring = "[[[0,0],[1,0],[1,1],[0,0]]]";
        let expected = format!(
            r#"{{"type":"GeometryCollection","geometries":[{{"type":"MultiPolygon","coordinates":[{ring},{ring}]}},{line},{{"type":"GeometryCollection","geometries":[]}}]}}"#
        );
        assert_eq!(to_geojson(&all).unwrap(), expected);
        assert!(serde_json::from_str::<Value>(&expected).is_ok());

        // In a list, GeoJSON has no form for points without a place.
        let nowhere = wkb(1, is_little, &|out| points(out, &[f64::NAN; 2]));
        let place = wkb(1, is_little, &|out| points(out, &[1., 2.]));
        let expected = r#"{"type":"Point","coordinates":[]}"#;
        assert_eq!(to_geojson(&nowhere).unwrap(), expected);
        for (members, expected) in [
            (vec![&nowhere], "[]"),
            (
                vec![&nowhere, &place, &nowhere, &place, &nowhere],
                "[[1,2],[1,2]]",
            ),
        ] {
            let some = wkb(4, is_little, &|out| {
                number(out, members.len() as u32);
                members.iter().for_each(|bytes| member(out, bytes));
            });
            let expected = format!(r#"{{"type":"MultiPoint","coordinates":{expected}}}"#);
            assert_eq!(to_geojson(&some).unwrap(), expected);
        }

        // Damage never leads to a crash or to other shapes.
        for end in 0..all.len() {
            assert!(to_geojson(&all[..end]).is_err());
        }
        assert!(to_geojson(&[&all[..], &[0]].concat()).is_err());
        let error = |bytes: &[u8]| to_geojson(bytes).unwrap_err().to_string();
        let mixed = wkb(6, is_little, &|out| {
            number(out, 1);
            member(out, &named);
        });
        let fault = "a WKB MultiPolygon cannot contain a LineString";
        assert_eq!(error(&mixed), fault);
        let curve = wkb(10, is_little, &|_| {});
        assert_eq!(error(&curve), "GeoJSON has no CurvePolygon");
        let nowhere = wkb(1, is_little, &|out| points(out, &[1., f64::INFINITY]));
        assert_eq!(error(&nowhere), "nonfinite coordinate");
        let huge = wkb(2, is_little, &|out| number(out, u32::MAX));
        assert!(error(&huge).contains("unexpected end"));
        let deep = (0..40).fold(named.clone(), |inner, _| {
            wkb(7, is_little, &|out| {
                number(out, 1);
                member(out, &inner);
            })
        });
        assert!(error(&deep).contains("too many nested"));
    }

    let mut random = Random(8);
    for _ in 0..200 {
        let exponent = random.float(-300., 300.);
        let mut place = || random.float(-1., 1.) * 10f64.powf(exponent);
        let ring: Vec<[f64; 2]> = (0..5).map(|_| [place(), place()]).collect();
        let ring = [&ring[..], &ring[..1]].concat();
        let text = json!({"type": "Polygon", "coordinates": [ring]}).to_string();
        let shape = read_text(&text).unwrap();
        let again = to_geojson(&shape.to_wkb()).unwrap();
        assert_eq!(read_text(&again).unwrap().points, shape.points);
    }
}

#[test]
fn geojson_becomes_wkb_with_all_its_numbers() {
    let to_wkb = |text: &str| {
        let mut out = Vec::new();
        wkb::from_geojson(serde_json::from_str(text)?, &mut out).map(|()| out)
    };
    /// Lists in lists, with points in the innermost ones.
    fn lists(depth: usize, dimensions: i64, random: &mut Random) -> Value {
        match depth {
            0 => (0..dimensions).map(|_| random.float(-180., 180.)).collect(),
            _ => (0..random.int(1, 4))
                .map(|_| lists(depth - 1, dimensions, random))
                .collect(),
        }
    }
    let types = [
        ("Point", 0),
        ("MultiPoint", 1),
        ("LineString", 1),
        ("MultiLineString", 2),
        ("Polygon", 2),
        ("MultiPolygon", 3),
    ];
    let mut random = Random(5);
    for round in 0..400 {
        // Each part of a collection has its own number of dimensions.
        let part = |random: &mut Random| {
            let (name, depth) = types[random.int(0, 5) as usize];
            let dimensions = random.int(2, 3);
            json!({"type": name, "coordinates": lists(depth, dimensions, random)})
        };
        let one = part(&mut random);
        let zone = match round % 4 {
            0 => json!({"type": "GeometryCollection", "geometries": [
                one, part(&mut random), {"type": "GeometryCollection", "geometries": []},
            ]}),
            _ => one,
        };
        let mut text = String::new();
        write_loosely(&zone, &mut random, &mut text);
        let mut again = Vec::new();
        wkb::to_geojson(&to_wkb(&text).unwrap(), &mut again).unwrap();
        let again: Value = serde_json::from_slice(&again).unwrap();
        assert_eq!(again, zone, "{text}");
    }
    for (name, depth) in &types[1..] {
        for inner in 0..*depth {
            let list = format!("{}{}", "[".repeat(inner + 1), "]".repeat(inner + 1));
            let text = format!(r#"{{"type":"{name}","coordinates":{list}}}"#);
            let mut again = Vec::new();
            wkb::to_geojson(&to_wkb(&text).unwrap(), &mut again).unwrap();
            assert_eq!(String::from_utf8(again).unwrap(), text);
        }
    }
    // There is no name for what follows the height.
    let bytes = to_wkb(r#"{"type": "Point", "coordinates": [1, 2, 3, 4]}"#).unwrap();
    assert_eq!(bytes[1..5], 1001_u32.to_le_bytes());
    assert_eq!(bytes.len(), 5 + 3 * 8);

    // What WKB has no place for, and what has a fault, stays as it is in the file.
    let deep = (0..40).fold(square(0.).to_string(), |inner, _| {
        format!(r#"{{"type": "GeometryCollection", "geometries": [{inner}]}}"#)
    });
    for text in [
        r#"{"type": "Point", "coordinates": []}"#,
        r#"{"type": "Point", "coordinates": [1]}"#,
        r#"{"type": "Point", "coordinates": [1, null]}"#,
        r#"{"type": "Point", "coordinates": [1, 2, null]}"#,
        r#"{"type": "Point"}"#,
        r#"{"type": "Circle", "coordinates": [1, 2]}"#,
        r#"{"coordinates": [1, 2]}"#,
        r#"{"type": "GeometryCollection"}"#,
        r#"{"type": "LineString", "coordinates": [[1, 2], [3, 4, 5]]}"#,
        r#"{"type": "LineString", "coordinates": [[1, 2, 3], [3, 4]]}"#,
        r#"{"type": "LineString", "coordinates": [[1, 2], 3]}"#,
        r#"{"type": "Polygon", "coordinates": [[1, 2], [3, 4]]}"#,
        &deep,
        "7",
    ] {
        assert!(to_wkb(text).is_err(), "{text}");
        let collection = format!("[{text}, {}]", square(2.));
        let read = |form| read_geojson(&collection, &Include::Nothing, form).unwrap();
        let outlines = read(Form::Wkb).outlines;
        assert_eq!(outlines.0.get(0), text.as_bytes());
        assert_eq!(outlines.0.get(1)[0], 1);
        if Shape::default()
            .read_bytes(text.as_bytes(), &CANCEL)
            .is_err()
        {
            assert_eq!(read(Form::Short).outlines.0.get(0), text.as_bytes());
        }
    }
}

/// Files that GDAL writes, which are read here and by GDAL.
#[cfg(feature = "gdal")]
mod with_gdal {
    use super::*;
    use gdal::{
        DriverManager,
        spatial_ref::SpatialRef,
        vector::{Feature, Geometry, LayerAccess, LayerOptions, OGRFieldType},
    };
    use gdal_sys::OGRwkbGeometryType;
    use std::path::Path;

    const FORMATS: [(&str, &str); 3] = [
        ("gpkg", "GPKG"),
        ("fgb", "FlatGeobuf"),
        ("shp", "ESRI Shapefile"),
    ];

    /// A ring around a square, of which the first corner is a random one.
    fn ring(x: f64, y: f64, size: f64, is_hole: bool, random: &mut Random) -> Value {
        let mut corners = [[x, y], [x + size, y], [x + size, y + size], [x, y + size]];
        if is_hole {
            corners.reverse();
        }
        corners.rotate_left(random.int(0, 3) as usize);
        json!([corners[0], corners[1], corners[2], corners[3], corners[0]])
    }

    /// Squares next to each other, some with a hole, and some of these with an island in it.
    fn outline(random: &mut Random) -> Value {
        let mut parts = Vec::new();
        for i in 0..random.int(1, 4) {
            let x = 10. * i as f64 + random.float(0., 1.);
            let y = random.float(0., 80.);
            let mut rings = vec![ring(x, y, 9., false, random)];
            for hole in 0..random.int(0, 2) {
                let at = 0.5 + 4. * hole as f64;
                rings.push(ring(x + at, y + at, 3.75, true, random));
                if random.int(0, 1) == 1 {
                    parts.push(json!([ring(x + at + 1., y + at + 1., 1.5, false, random)]));
                }
            }
            parts.push(json!(rings));
        }
        match parts.len() {
            1 => json!({"type": "Polygon", "coordinates": parts[0]}),
            _ => json!({"type": "MultiPolygon", "coordinates": parts}),
        }
    }

    /// A value for a field of each of the types below, some with every digit that there can be.
    fn values(random: &mut Random) -> [String; 6] {
        let whole = random.int(-1_000_000, 1_000_000);
        let [month, day, hour] = [12, 28, 23].map(|most| random.int(1, most));
        [
            ["a", "", "é, \"b\"\n", "日本語", " c ", "null"][random.int(0, 5) as usize].into(),
            whole.to_string(),
            (whole * 987_654_321).to_string(),
            (whole as f64 / 1024.).to_string(),
            format!("{:04}-{month:02}-{day:02}", random.int(1000, 3000)),
            format!("2024-{month:02}-{day:02}T{hour:02}:59:{:02}Z", day + 1),
        ]
    }

    /// Write random zones, of which some lack an outline or some of the properties.
    fn write(path: &Path, driver: &str, code: u32, count: usize, seed: u64) {
        let mut random = Random(seed);
        // Without zones and index, some versions of GDAL write nothing at all.
        let has_index = seed.is_multiple_of(2) || count == 0;
        let driver = DriverManager::get_driver_by_name(driver).unwrap();
        let mut dataset = driver.create_vector_only(path).unwrap();
        let options = match has_index {
            false if path.extension().unwrap() != "shp" => &["SPATIAL_INDEX=NO"][..],
            _ => &[],
        };
        let layer = dataset.create_layer(LayerOptions {
            name: "zones",
            srs: Some(&SpatialRef::from_epsg(code).unwrap()),
            ty: match path.extension().unwrap() == "shp" {
                true => OGRwkbGeometryType::wkbPolygon,
                false => OGRwkbGeometryType::wkbUnknown,
            },
            options: Some(options),
        });
        let layer = layer.unwrap();
        let mut fields = vec![
            ("name", OGRFieldType::OFTString),
            ("whole", OGRFieldType::OFTInteger),
            ("large", OGRFieldType::OFTInteger64),
            ("real", OGRFieldType::OFTReal),
            ("day", OGRFieldType::OFTDate),
        ];
        if path.extension().unwrap() != "shp" {
            fields.push(("time", OGRFieldType::OFTDateTime));
        }
        layer.create_defn_fields(&fields).unwrap();
        for _ in 0..count {
            let mut feature = Feature::new(layer.defn()).unwrap();
            // The index of FlatGeobuf has no place for one that is missing.
            if has_index || random.int(0, 9) > 0 {
                let outline = outline(&mut random).to_string();
                let outline = Geometry::from_geojson(&outline).unwrap();
                feature.set_geometry(outline).unwrap();
            }
            for (i, value) in values(&mut random)[..fields.len()].iter().enumerate() {
                if random.int(0, 9) > 0 {
                    feature.set_field_string(i, value).unwrap();
                }
            }
            feature.create(&layer).unwrap();
        }
        dataset.close().unwrap();
    }

    fn wanted<'a>(path: &'a Path, include: &'a Include, form: Form) -> Wanted<'a> {
        Wanted {
            path: path.to_str().unwrap(),
            layer: None,
            include,
            values: true,
            form,
        }
    }

    #[test]
    fn zones_are_the_same_as_with_gdal() {
        let folder = tempfile::tempdir().unwrap();
        // The last codes are of a CRS with other axes, with a name that ESRI writes differently,
        // and with parameters that are only in its description.
        let codes = [4326, 3857, 32631, 2056, 27700, 5070];
        for (i, code) in codes.into_iter().enumerate() {
            for (suffix, driver) in FORMATS {
                let path = folder.path().join(format!("zones{i}.{suffix}"));
                write(&path, driver, code, [700, 1, 0][i % 3], i as u64 + 1);
                for include in [
                    Include::Everything,
                    Include::Nothing,
                    Include::These(vec!["real".into(), "name".into()]),
                ] {
                    for form in [Form::Short, Form::Wkb, Form::GeoJson] {
                        let wanted = wanted(&path, &include, form);
                        let own =
                            read_place(suffix, &Place::Folder(path.clone()), &wanted, 3, &CANCEL);
                        let own = own.unwrap();
                        let gdal = ogr::read(suffix, &wanted, &CANCEL).unwrap();
                        let name = format!("{} {include:?}", path.display());
                        assert_eq!(own.crs, Some(format!("EPSG:{code}")), "{name}");
                        assert_eq!(own.crs, gdal.crs, "{name}");
                        assert_eq!(own.times, gdal.times, "{name}");
                        assert_eq!(own.warnings, gdal.warnings, "{name}");
                        assert_eq!(own.columns.len(), gdal.columns.len(), "{name}");
                        assert_eq!(own.outlines.len(), gdal.outlines.len(), "{name}");
                        for zone in 0..own.outlines.len() {
                            let [one, other] =
                                [&own, &gdal].map(|found| found.outlines.0.get(zone));
                            assert!(one == other, "{name}: outline {zone}");
                            for (one, other) in own.columns.iter().zip(&gdal.columns) {
                                assert_eq!(one.0, other.0, "{name}");
                                let [one, other] = [one, other].map(|column| column.1.get(zone));
                                assert_eq!(one, other, "{name}: zone {zone}");
                            }
                        }
                    }
                }
            }
        }
    }

    /// A damaged file is an error, or has other zones. In no case may it be the end of the program,
    /// or take all memory.
    #[test]
    fn damaged_files_do_no_harm() {
        let folder = tempfile::tempdir().unwrap();
        for (seed, (suffix, driver)) in FORMATS.into_iter().enumerate() {
            let path = folder.path().join(format!("zones.{suffix}"));
            write(&path, driver, 4326, 60, seed as u64 + 1);
            let mut parts = vec![path.clone()];
            if suffix == "shp" {
                parts.extend(["shx", "dbf", "prj"].map(|suffix| path.with_extension(suffix)));
            }
            let contents: Vec<_> = parts
                .iter()
                .map(|part| std::fs::read(part).unwrap())
                .collect();
            let mut random = Random(seed as u64 + 1);
            for _ in 0..400 {
                let part = random.int(0, parts.len() as i64 - 1) as usize;
                let mut damaged = contents[part].clone();
                for _ in 0..[1, 1, 3, 20][random.int(0, 3) as usize] {
                    // Most often near the beginning, where the headers are.
                    let most = damaged
                        .len()
                        .min([80, 600, usize::MAX][random.int(0, 2) as usize]);
                    let at = random.int(0, most as i64 - 1) as usize;
                    match random.int(0, 3) {
                        0 => damaged[at] ^= 1 << random.int(0, 7),
                        1 => damaged[at] = [0, 1, 0x7f, 0x80, 0xff][random.int(0, 4) as usize],
                        2 => {
                            let end = (at + 4).min(damaged.len());
                            damaged[at..end].fill([0, 0x7f, 0xff][random.int(0, 2) as usize]);
                        }
                        _ if random.int(0, 9) == 0 => damaged.truncate(at + 1),
                        _ => {}
                    }
                }
                std::fs::write(&parts[part], damaged).unwrap();
                let form = [Form::Short, Form::Wkb, Form::GeoJson][random.int(0, 2) as usize];
                let wanted = wanted(&path, &Include::Everything, form);
                let place = Place::Folder(path.clone());
                if let Ok(found) = read_place(suffix, &place, &wanted, 2, &CANCEL) {
                    let mut shape = Shape::default();
                    for zone in 0..found.outlines.len() {
                        let _ = found.outlines.read(zone, &mut shape, &CANCEL);
                    }
                }
                std::fs::write(&parts[part], &contents[part]).unwrap();
            }
        }
    }
}
