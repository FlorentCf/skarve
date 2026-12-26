//! Definitions as PROJJSON.
use super::{
    definition::{Base, Definition, points, shift},
    methods::{Conversion, Parameter, angle, length},
    names::number,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

pub(super) fn read(text: &str) -> Result<Definition> {
    let value = serde_json::from_str(text)?;
    crs(&value).or_else(|fault| {
        if is_semantic_fault(&fault) {
            return Err(fault);
        }
        id(&value).and_then(Definition::numbered).ok_or(fault)
    })
}

fn is_semantic_fault(fault: &anyhow::Error) -> bool {
    let text = fault.to_string();
    text.contains("its axes point to")
        || text.contains("its coordinates are")
        || text.contains("its axes have different units")
        || text.contains("its way to")
        || text.contains("is not a number")
        || text.contains("impossible")
        || text.contains("above the ground")
}

/// Definitions may contain others, but not many.
fn crs(value: &Value) -> Result<Definition> {
    let kind = value["type"].as_str().unwrap_or_default();
    match kind {
        "ProjectedCRS" => projected(value),
        "GeographicCRS" | "GeodeticCRS" => {
            check(&value["coordinate_system"])?;
            let mut base = base(value)?;
            base.unit = unit_of_axes(value)?.map_or(1., angle);
            Ok(Definition {
                name: name(value),
                number: id(value),
                base,
                conversion: None,
            })
        }
        "DerivedGeographicCRS" | "DerivedGeodeticCRS" => {
            check(&value["coordinate_system"])?;
            let unit = unit_of_axes(value)?.map_or(1., angle).to_radians();
            Ok(Definition {
                name: name(value),
                number: id(value),
                base: base(&value["base_crs"])?,
                conversion: Some(conversion(&value["conversion"], unit, None)?),
            })
        }
        "CompoundCRS" => crs(value["components"]
            .get(0)
            .context("its components are missing")?),
        "BoundCRS" => {
            let mut source = crs(&value["source_crs"])?;
            let way = &value["transformation"];
            let mut values = way["parameters"].as_array().into_iter().flatten();
            if values.any(|parameter| parameter["value"] == "@null") {
                // This says that there is no difference.
                return Ok(source);
            }
            let method = way["method"]["name"].as_str().unwrap_or_default();
            source.bind(crs(&value["target_crs"])?, shift(method, &parameters(way)?))?;
            Ok(source)
        }
        _ => bail!("it is not tied to the Earth, as it is a {kind}"),
    }
}

/// Whether the axes are those of longitudes and latitudes.
fn check(system: &Value) -> Result<()> {
    let kind = system["subtype"].as_str().unwrap_or("ellipsoidal");
    ensure!(kind == "ellipsoidal", "its coordinates are {kind}");
    for axis in directions(system) {
        ensure!(
            !["west", "south"].contains(&axis),
            "its axes point to the {axis}"
        );
    }
    Ok(())
}

fn directions(system: &Value) -> Vec<&str> {
    let axes = system["axis"].as_array().into_iter().flatten();
    axes.filter_map(|axis| axis["direction"].as_str()).collect()
}

fn name(value: &Value) -> String {
    value["name"].as_str().unwrap_or_default().to_owned()
}

/// Its number in the dataset of EPSG or Esri.
fn id(value: &Value) -> Option<u32> {
    let id = value.get("id").or_else(|| value["ids"].get(0))?;
    let code = match &id["code"] {
        Value::String(code) => code.clone(),
        code => code.to_string(),
    };
    number(id["authority"].as_str()?, &code)
}

/// How many metres or radians a unit has.
fn size(unit: &Value) -> Result<Option<f64>> {
    let size = match unit {
        Value::Null => return Ok(None),
        Value::String(name) => match name.as_str() {
            "metre" | "unity" => Some(1.),
            "degree" => Some(1f64.to_radians()),
            _ => None,
        },
        unit => unit["conversion_factor"].as_f64(),
    };
    let size = size.filter(|size| *size > 0.);
    Ok(Some(size.with_context(|| {
        format!("the unit {unit} is not known")
    })?))
}

fn unit_of_axes(value: &Value) -> Result<Option<f64>> {
    let axes = &value["coordinate_system"]["axis"];
    ensure!(
        axes[0]["unit"] == axes[1]["unit"],
        "its axes have different units"
    );
    size(&axes[0]["unit"])
}

/// A number with or without a unit, in metres or radians.
fn quantity(value: &Value) -> Result<Option<f64>> {
    let (number, unit) = match value {
        Value::Null => return Ok(None),
        Value::Object(parts) => (
            &value["value"],
            size(parts.get("unit").unwrap_or(&Value::Null))?,
        ),
        number => (number, None),
    };
    let number = number.as_f64().context("a number is missing")?;
    Ok(Some(number * unit.unwrap_or(1.)))
}

/// Longitudes and latitudes, with what they are based on.
fn base(value: &Value) -> Result<Base> {
    let datum = value.get("datum").or_else(|| value.get("datum_ensemble"));
    let datum = datum.context("its datum is missing")?;
    let ellipsoid = &datum["ellipsoid"];
    let of = |key: &str| quantity(&ellipsoid[key]);
    let axes = match (
        of("radius")?,
        of("semi_major_axis")?,
        of("semi_minor_axis")?,
    ) {
        (Some(radius), ..) => (radius, radius),
        (_, Some(a), Some(b)) => (a, b),
        (_, Some(a), None) => match of("inverse_flattening")? {
            Some(flattening) if flattening != 0. => (a, a - a / flattening),
            Some(_) => (a, a),
            None => bail!("the flattening of its ellipsoid is missing"),
        },
        _ => bail!("its ellipsoid is missing"),
    };
    let pm = datum
        .get("prime_meridian")
        .or_else(|| value.get("prime_meridian"));
    let meridian = match pm.map_or(&Value::Null, |pm| &pm["longitude"]) {
        Value::Null => 0.,
        // Without a unit, this is in degrees.
        Value::Number(degrees) => degrees.as_f64().context("a number is missing")?,
        longitude => {
            let unit = size(&longitude["unit"])?.map_or(1., angle);
            longitude["value"].as_f64().context("a number is missing")? * unit
        }
    };
    Ok(Base {
        name: name(value),
        number: id(value),
        datum: name(datum),
        datum_number: id(datum),
        axes,
        meridian,
        unit: 1.,
        shift: None,
    })
}

fn projected(value: &Value) -> Result<Definition> {
    let unit = length(unit_of_axes(value)?.unwrap_or(1.));
    let axes = points(&directions(&value["coordinate_system"]));
    Ok(Definition {
        name: name(value),
        number: id(value),
        base: base(&value["base_crs"])?,
        conversion: Some(conversion(&value["conversion"], unit, axes)?),
    })
}

fn conversion(value: &Value, unit: f64, axes: Option<[u8; 2]>) -> Result<Conversion> {
    let method = value["method"]["name"].as_str();
    Ok(Conversion {
        method: method.context("its projection is missing")?.to_owned(),
        parameters: parameters(value)?,
        angle: 1.,
        length: 1.,
        unit,
        axes,
    })
}

fn parameters(value: &Value) -> Result<Vec<Parameter>> {
    let parameters = value["parameters"].as_array().into_iter().flatten();
    let parameters = parameters.filter(|parameter| parameter["value"].is_number());
    let read = |parameter: &Value| {
        Ok(Parameter {
            name: name(parameter),
            value: parameter["value"].as_f64().context("a number is missing")?,
            unit: size(&parameter["unit"])?,
        })
    };
    parameters.map(read).collect()
}
