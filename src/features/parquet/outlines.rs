//! Which column has the outlines, in which form, and what is said about them.
use super::{
    super::{refusal, unsupported},
    footer::{Edges, Field, Footer, Form, Leaf, Meaning, Physical},
    nested::{Cursor, skip},
};
use crate::geotiff_crs::described_name;
use anyhow::{Context, Result, ensure};
use serde_json::Value;

/// What the column is called if the file does not say which one it is.
const NAMES: [&str; 4] = ["geometry", "geom", "wkb_geometry", "wkb"];
/// The coordinates of GeoParquet and Parquet, unless they say something else.
const LONGITUDE_LATITUDE: &str = "OGC:CRS84";

/// The column with the outlines.
#[derive(Debug)]
pub(super) struct Outlines<'a> {
    pub field: &'a Field,
    /// How they are stored if that is not WKB.
    pub lists: Option<Lists>,
    pub crs: Option<String>,
    /// The column with a box around each of them, which only says where to look for them.
    pub boxes: Option<String>,
    pub warnings: Vec<String>,
}

impl<'a> Outlines<'a> {
    pub fn find(footer: &'a Footer) -> Result<Self> {
        let geo = footer
            .notes
            .get("geo")
            .map(|text| serde_json::from_str(text));
        let geo: Value = geo
            .transpose()
            .context("what it says about its outlines is no JSON")?
            .unwrap_or_default();
        let named = |name: &str| footer.fields.iter().find(|field| field.name == name);
        let primary = geo["primary_column"].as_str().and_then(named);
        let is = |field: &&Field, right: fn(&Meaning) -> bool| match &field.form {
            Form::Leaf(leaf) => {
                leaf.physical == Physical::Bytes && leaf.most_repeated == 0 && right(&leaf.meaning)
            }
            _ => false,
        };
        let outline = |field: &&Field| is(field, |meaning| matches!(meaning, Meaning::Outline(..)));
        let binary = |field: &&Field| is(field, |meaning| *meaning == Meaning::Bytes);
        let field = primary
            .or_else(|| footer.fields.iter().find(outline))
            .or_else(|| NAMES.into_iter().filter_map(named).find(binary))
            .or_else(|| footer.fields.iter().find(binary));
        let field = field.ok_or_else(|| {
            refusal(format!(
                "the table has no column with WKB, such as {}",
                NAMES[0]
            ))
        })?;
        let mut found = Self {
            field,
            lists: None,
            crs: None,
            boxes: None,
            warnings: Vec::new(),
        };
        let about = &geo["columns"][&field.name];
        let (mut crs, mut edges, mut has_native_crs) = (None, Edges::Planar, false);
        if let Form::Leaf(leaf) = &field.form
            && let Meaning::Outline(named, own_edges) = &leaf.meaning
        {
            has_native_crs = true;
            let named = named
                .as_deref()
                .filter(|name| !name.is_empty())
                .unwrap_or(LONGITUDE_LATITUDE);
            // This number means that nobody knows it.
            crs = (named != "srid:0").then_some(named);
            edges = *own_edges;
        }
        let text;
        if about.is_object() {
            if about["edges"]
                .as_str()
                .is_some_and(|edges| edges != "planar")
            {
                edges = Edges::Spherical;
            }
            crs = match about.get("crs") {
                None if has_native_crs => crs,
                None => Some(LONGITUDE_LATITUDE),
                // Nobody knows it.
                Some(Value::Null) => None,
                // This is how the first versions named it.
                Some(Value::String(wkt)) => Some(wkt),
                Some(description) => {
                    text = description.to_string();
                    Some(&text)
                }
            };
            let boxes = &about["covering"]["bbox"]["xmin"][0];
            found.boxes = boxes.as_str().map(str::to_owned);
            let encoding = about["encoding"].as_str().unwrap_or("WKB");
            if !encoding.eq_ignore_ascii_case("wkb") {
                found.lists = Some(Lists::of(field, encoding)?);
            }
        }
        if found.lists.is_none() {
            let is_wkb = matches!(
                &field.form,
                Form::Leaf(leaf) if leaf.physical == Physical::Bytes && leaf.most_repeated == 0
            );
            ensure!(
                is_wkb,
                refusal(format!(
                    "the column {} does not contain WKB outlines",
                    field.name
                ))
            );
        }
        if let Some(crs) = crs {
            found.crs = named_crs(crs, footer);
            if found.crs.is_none() {
                let text: String = crs.chars().take(100).collect();
                let warning = format!("the zones name a CRS that is not known: {text}");
                found.warnings.push(warning);
            }
        }
        if edges == Edges::Spherical {
            found.warnings.push(
                "the edges of the zones are shortest ways on the globe, and are measured as \
                 straight lines between their coordinates"
                    .into(),
            );
        }
        Ok(found)
    }
}

/// The CRS that a text describes, in one of the ways that Parquet knows.
fn named_crs(text: &str, footer: &Footer) -> Option<String> {
    if let Some(code) = text.strip_prefix("srid:") {
        return described_name(&format!("EPSG:{code}"));
    }
    match text.strip_prefix("projjson:") {
        Some(name) => described_name(footer.notes.get(name)?),
        None => described_name(text),
    }
}

/// Outlines as lists of numbers, in the forms of GeoArrow.
#[derive(Debug)]
pub(super) struct Lists {
    /// The number of its type in WKB.
    kind: u8,
    /// The definition level from which on there is an outline.
    defined: u8,
    /// The same for an item of each list, from the outermost to the one with the points.
    items: Vec<u8>,
    /// The columns with x, y and heights, if there are any.
    coordinates: Vec<Leaf>,
}

impl Lists {
    fn of(field: &Field, encoding: &str) -> Result<Self> {
        let encoding = encoding.to_ascii_lowercase();
        let encoding = encoding.strip_prefix("geoarrow.").unwrap_or(&encoding);
        let other = || unsupported(format!("its outlines are stored as {encoding}"));
        ensure!(field.repeated.is_none(), other());
        let (kind, depth) = match encoding {
            "point" => (1, 0),
            "linestring" => (2, 1),
            "polygon" => (3, 2),
            "multipoint" => (4, 1),
            "multilinestring" => (5, 2),
            "multipolygon" => (6, 3),
            _ => return Err(other()),
        };
        let mut items = Vec::new();
        let mut inner = field;
        while let Form::List(repeated) = &inner.form {
            items.push(repeated.defined);
            inner = match &repeated.form {
                Form::Struct(members) if members.len() == 1 => &members[0],
                _ => repeated,
            };
        }
        let Form::Struct(members) = &inner.form else {
            return Err(other());
        };
        let member = |name: &str| {
            let member = members.iter().find(|field| field.name == name)?;
            match &member.form {
                Form::Leaf(leaf) if leaf.is_double() && leaf.most_repeated == depth as u8 => {
                    Some(leaf)
                }
                _ => None,
            }
        };
        let (Some(x), Some(y)) = (member("x"), member("y")) else {
            return Err(other());
        };
        ensure!(items.len() == depth, other());
        Ok(Self {
            kind,
            defined: field.defined,
            items,
            coordinates: [x, y].into_iter().chain(member("z")).cloned().collect(),
        })
    }

    /// The columns with coordinates, also those with heights if they are wanted.
    pub fn coordinates(&self, have_heights: bool) -> Vec<Leaf> {
        let count = if have_heights { 3 } else { 2 };
        self.coordinates.iter().take(count).cloned().collect()
    }

    /// Write the outline of a row as WKB, or nothing if it is missing.
    pub fn write_row(&self, columns: &mut [Cursor<'_>], out: &mut Vec<u8>) -> Result<()> {
        if columns[0].defined()? < self.defined {
            return skip(columns);
        }
        let begin = |kind: u8, columns: &[Cursor<'_>], out: &mut Vec<u8>| {
            out.push(1);
            let kind = u32::from(kind) + if columns.len() > 2 { 1000 } else { 0 };
            out.extend(kind.to_le_bytes());
        };
        begin(self.kind, columns, out);
        // Where it says how many items each list has, and how many there are so far.
        let depth = self.items.len();
        let mut lists: [Option<(usize, u32)>; 3] = [None; 3];
        let open = |list: usize, lists: &mut [Option<(usize, u32)>; 3], out: &mut Vec<u8>| {
            if list < lists.len() {
                lists[list..].fill(None);
            }
            if list < depth {
                lists[list] = Some((out.len(), 0));
                out.extend([0; 4]);
            }
        };
        open(0, &mut lists, out);
        let mut new = 0;
        loop {
            let defined = columns[0].defined()?;
            let is_there = self.items[new..].iter().all(|level| defined >= *level);
            for (list, level) in self.items.iter().enumerate().skip(new) {
                if defined < *level {
                    break;
                }
                let (at, count) = lists[list]
                    .as_mut()
                    .context("the file is damaged: an outline has broken lists")?;
                *count += 1;
                out[*at..*at + 4].copy_from_slice(&count.to_le_bytes());
                if list == 0 && self.kind > 3 {
                    // Each part of such an outline is one itself.
                    begin(self.kind - 3, columns, out);
                }
                open(list + 1, &mut lists, out);
            }
            if is_there {
                for column in columns.iter_mut() {
                    let value = column.next()?;
                    match value.is_empty() {
                        true => out.extend(f64::NAN.to_le_bytes()),
                        false => out.extend(value),
                    }
                }
            } else {
                skip(columns)?;
            }
            let level = columns[0].repeated();
            ensure!(
                columns[1..]
                    .iter_mut()
                    .all(|column| column.repeated() == level),
                "the file is damaged: lists that belong together have different lengths"
            );
            match level {
                0 => return Ok(()),
                level => new = usize::from(level) - 1,
            }
            ensure!(
                new < depth && lists[new].is_some(),
                "the file is damaged: an outline has too many lists"
            );
        }
    }
}
