use super::*;
use crate::coverage::tests::Random;
use serde_json::{Value, json};
use std::io::Write;

const CANCEL: AtomicBool = AtomicBool::new(false);

fn features(text: &str, include: &Include) -> Result<Features> {
    let wanted = Wanted {
        path: "test",
        layer: None,
        include,
        geometries: true,
    };
    geojson::read(text, &wanted, 2, &CANCEL)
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
        let values = &found.columns[0].1;
        let geometries = found.geometries.unwrap();
        assert_eq!(
            (values.len(), geometries.len()),
            (found.outlines.len(), found.outlines.len())
        );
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
        let value = found.columns[0].1[i].as_deref().map(RawValue::get);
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
fn properties_stay_as_they_are() {
    let text = r#"[
        {"type": "Feature", "geometry": null, "properties": {"b": 1.50, "a": "x\ty\"é"}},
        {"type": "Feature", "geometry": null},
        {"type": "Feature", "geometry": null, "properties": {"c": {"d": [1, 2]}, "a": null, "b": 12345678901234567890}}
    ]"#;
    let read = |include: Include| {
        let found = features(text, &include).unwrap();
        let texts = |values: &Values| -> Vec<Option<String>> {
            values
                .iter()
                .map(|v| v.as_ref().map(|v| v.get().to_owned()))
                .collect()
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
fn geojson_can_name_its_crs() {
    let read = |crs: Value| {
        let text = json!({"type": "FeatureCollection", "crs": crs, "features": []});
        let found = features(&text.to_string(), &Include::Nothing).unwrap();
        assert_eq!(found.implied_crs, Some(LONGITUDE_LATITUDE));
        found.crs
    };
    let named = |name: &str| json!({"type": "name", "properties": {"name": name}});
    let name = "urn:ogc:def:crs:EPSG::32631";
    assert_eq!(read(named(name)).as_deref(), Some(name));
    let coded = json!({"type": "EPSG", "properties": {"code": 32631}});
    assert_eq!(read(coded).as_deref(), Some("EPSG:32631"));
    assert_eq!(read(Value::Null), None);
    assert_eq!(
        read(json!({"type": "link", "properties": {"href": "there"}})),
        None
    );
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
            geometries: false,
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
        assert!(found.geometries.is_none());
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
    assert!(error("b.wkb", &wkb, &Include::Everything).contains("has no properties to include"));
    assert!(error("b.geojson", b"\xff\xfe", &Include::Nothing).contains("not text in UTF-8"));
    let other = error("b.gpkg", b"nothing", &Include::Nothing);
    assert!(other.contains("cannot read zones from"), "{other}");
    #[cfg(not(feature = "gdal"))]
    assert!(other.contains("ogr2ogr zones.geojson"), "{other}");
}
