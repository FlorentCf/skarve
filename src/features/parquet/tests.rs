//! `tests/test_parquet_files.py` compares many more files with what other programs read.
use super::*;
use crate::{
    coverage::tests::Random,
    features::{Include, Zones},
};
use serde_json::{Value, json};

const CANCEL: AtomicBool = AtomicBool::new(false);
/// Two zones with one that is missing between them, written by pyarrow.
const ZONES: &[u8] = include_bytes!("../../../tests/support/zones.parquet");
/// The same, written by DuckDB with newer ways to store values.
const NEWER: &[u8] = include_bytes!("../../../tests/support/newer.parquet");

fn read_bytes(bytes: &[u8], include: &Include, form: Form) -> Result<Features> {
    let wanted = Wanted {
        path: "test",
        layer: None,
        include,
        values: true,
        form,
    };
    // The description does not have to be in the part that is read first.
    let end = &bytes[bytes.len().saturating_sub(600)..];
    let file = Partly::Here(Input::Bytes(bytes.to_vec()));
    read_file(&file, end, &wanted, 1, &CANCEL)
}

/// The values of a column. Those that are missing are null.
fn values(found: &Features, name: &str) -> Vec<Value> {
    let column = found.columns.iter().find(|(own, _)| own == name);
    let values = column
        .unwrap_or_else(|| panic!("no column {name}"))
        .1
        .iter();
    let read = |value: Option<&str>| value.map(|text| serde_json::from_str(text).unwrap());
    values
        .map(|value| read(value).unwrap_or_default())
        .collect()
}

#[test]
fn files_of_other_programs() {
    for bytes in [ZONES, NEWER] {
        let found = read_bytes(bytes, &Include::Everything, Form::GeoJson).unwrap();
        assert_eq!(found.crs.as_deref(), Some("EPSG:32631"));
        assert_eq!(found.warnings, [""; 0]);
        let outline = |i| {
            let text = found.outlines.text(i)?;
            Some(serde_json::from_str::<Value>(text).unwrap())
        };
        assert_eq!(outline(0).unwrap()["type"], "Polygon");
        assert!(outline(1).is_none());
        let parts = &outline(2).unwrap()["coordinates"];
        assert_eq!(parts[1][0][0], json!([500_010, 5_999_920]));
        for (name, expected) in [
            ("id", json!([7, 8, -9])),
            ("name", json!(["a, b", null, "Zürich"])),
            (
                "names",
                json!([{"primary": "x", "rank": 1}, null, {"primary": null, "rank": 3}]),
            ),
            ("tags", json!([["u", null, "v"], [], null])),
            ("real", json!([0.1, null, 2.5])),
            ("single", json!([0.1, 1e10, null])),
            ("price", json!([1.5, null, -0.05])),
            ("is_new", json!([true, null, false])),
            ("day", json!(["2024-02-29", null, "1969-12-31"])),
            (
                "time",
                json!(["2024-02-29T01:02:03Z", null, "1969-12-31T23:59:59.500Z"]),
            ),
        ] {
            assert_eq!(json!(values(&found, name)), expected, "{name}");
        }
        let names: Vec<&str> = found.columns.iter().map(|(name, _)| &name[..]).collect();
        let expected = "id name names tags real single price is_new day time";
        assert_eq!(names.join(" "), expected);
        let times = [("day", Time::Date), ("time", Time::DateTime)];
        assert_eq!(
            found.times,
            times.map(|(name, kind)| (name.to_owned(), kind))
        );

        let some = Include::These(vec!["names.rank".into(), "day".into()]);
        let found = read_bytes(bytes, &some, Form::Short).unwrap();
        assert_eq!(
            values(&found, "names.rank"),
            [json!(1), Value::Null, json!(3)]
        );
        for (name, reason) in [
            (
                "geometry",
                "the zones have no column geometry; there are id, name",
            ),
            ("names.none", "the zones have no column names.none; "),
            ("tags.list", "the zones have no column tags.list; "),
        ] {
            let error = read_bytes(bytes, &Include::These(vec![name.into()]), Form::Short);
            let error = format!("{:#}", error.unwrap_err());
            assert!(error.contains(reason), "{error}");
        }
    }
}

#[test]
fn damaged_files_do_no_harm() {
    let (mut read, mut failed) = (0, 0);
    let mut try_one = |bytes: &[u8]| match read_bytes(bytes, &Include::Everything, Form::Wkb) {
        Ok(_) => read += 1,
        Err(_) => failed += 1,
    };
    for whole in [ZONES, NEWER] {
        let mut bytes = whole.to_vec();
        // Without the long text about its CRS, this is faster.
        let place = |text: &[u8]| whole.windows(text.len()).position(|part| part == text);
        let end = br#""code":32631}}"#;
        let crs = place(br#"{"type":"ProjectedCRS"#).unwrap()..place(end).unwrap() + end.len();
        bytes[crs.clone()].fill(b' ');
        bytes[crs.start..][..4].copy_from_slice(b"null");
        assert!(read_bytes(&bytes, &Include::Everything, Form::Wkb).is_ok());
        for end in (0..bytes.len()).step_by(3) {
            try_one(&bytes[..end]);
        }
        for at in (0..bytes.len()).filter(|at| !crs.contains(at)) {
            for other in [0, 0xff, bytes[at] ^ (1 << (at % 8))] {
                let before = std::mem::replace(&mut bytes[at], other);
                try_one(&bytes);
                bytes[at] = before;
            }
        }
    }
    assert!(read > 1000 && failed > 5000, "{read} {failed}");
}

/// A random number that is less than `end`.
fn below(end: u64, random: &mut Random) -> u64 {
    random.next() % end
}

/// A number with 7 bits in each byte.
fn number(mut value: u64, out: &mut Vec<u8>) {
    while value > 127 {
        out.push(value as u8 | 128);
        value >>= 7;
    }
    out.push(value as u8);
}

/// The same for numbers that can be negative.
fn signed(value: i64, out: &mut Vec<u8>) {
    number((value << 1 ^ value >> 63) as u64, out);
}

/// Something in a description.
enum Part {
    Int(i64),
    Text(&'static str),
    Struct(Vec<(u8, Part)>),
    List(Vec<Vec<(u8, Part)>>),
}

impl Part {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Int(value) => signed(*value, out),
            Self::Text(text) => {
                number(text.len() as u64, out);
                out.extend(text.as_bytes());
            }
            Self::Struct(members) => describe(members, out),
            Self::List(items) => {
                out.push(0xfc);
                number(items.len() as u64, out);
                items.iter().for_each(|members| describe(members, out));
            }
        }
    }
}

/// Write a structure, given the numbers and the values of its members.
fn describe(members: &[(u8, Part)], out: &mut Vec<u8>) {
    for (number, part) in members {
        let kind = match part {
            Part::Int(_) => 6,
            Part::Text(_) => 8,
            Part::List(_) => 9,
            Part::Struct(_) => 12,
        };
        out.push(kind);
        signed(i64::from(*number), out);
        part.write(out);
    }
    out.push(0);
}

/// A file with a single column, and what it says about itself.
struct Crafted {
    /// The type of the values, and how they are stored.
    physical: i64,
    encoding: i64,
    /// How many values there are.
    values: i64,
    rows: i64,
    page: Vec<u8>,
    /// How many bytes the page has after decompression, and how it is compressed.
    bytes: i64,
    codec: i64,
}

impl Crafted {
    fn new(page: Vec<u8>) -> Self {
        Self {
            physical: 6,
            encoding: 0,
            values: 1,
            rows: 1,
            bytes: page.len() as i64,
            page,
            codec: 0,
        }
    }

    fn write(&self) -> Vec<u8> {
        use Part::*;
        let mut out = b"PAR1".to_vec();
        let page = [
            (1, Int(0)),
            (2, Int(self.bytes)),
            (3, Int(self.page.len() as i64)),
            (
                5,
                Struct(vec![(1, Int(self.values)), (2, Int(self.encoding))]),
            ),
        ];
        describe(&page, &mut out);
        out.extend(&self.page);
        let bytes = out.len() as i64 - 4;
        let about = vec![
            (1, Int(self.physical)),
            (4, Int(self.codec)),
            (5, Int(self.values)),
            (7, Int(bytes)),
            (9, Int(4)),
        ];
        let start = out.len();
        let column = vec![(1, Int(self.physical)), (4, Text("geometry"))];
        let group = vec![
            (1, List(vec![vec![(3, Struct(about))]])),
            (3, Int(self.rows)),
        ];
        let file = [
            (2, List(vec![vec![(4, Text("root")), (5, Int(1))], column])),
            (3, Int(self.rows)),
            (4, List(vec![group])),
        ];
        describe(&file, &mut out);
        let length = (out.len() - start) as u32;
        out.extend(length.to_le_bytes());
        out.extend(b"PAR1");
        out
    }

    fn read(&self) -> Result<Features> {
        read_bytes(&self.write(), &Include::Nothing, Form::Wkb)
    }

    fn error(&self) -> String {
        format!("{:#}", self.read().unwrap_err())
    }
}

/// A value with its length in front of it.
fn long(value: &[u8]) -> Vec<u8> {
    [&(value.len() as u32).to_le_bytes(), value].concat()
}

#[test]
fn a_small_file_cannot_ask_for_much() {
    let whole = || Crafted::new(long(b"an outline"));
    assert_eq!(whole().read().unwrap().outlines.len(), 1);
    let memory = "it would take more than 1024 MiB of memory";
    // Eight times these numbers is a small one in 64 bits.
    for values in [1 << 27, 1 << 61, (1 << 61) + 1, i64::MAX] {
        for encoding in [0, 2, 3, 5, 6, 7, 9] {
            let file = Crafted {
                values,
                rows: values,
                encoding,
                ..whole()
            };
            assert!(file.error().contains(memory), "{}", file.error());
        }
    }
    let file = Crafted {
        bytes: 1 << 40,
        codec: 1,
        ..whole()
    };
    assert!(file.error().contains(memory), "{}", file.error());
    // Pages with nothing in them, of which each needs more memory than it has bytes.
    let input = Input::Bytes(vec![0; 6_000_000]);
    let chunk = footer::Chunk {
        values: 1,
        bytes: 6_000_000,
        ..Default::default()
    };
    let error = Pages::find(&input, &chunk, &Growth::of(6_000_000)).unwrap_err();
    assert!(error.to_string().contains(memory), "{error}");
}

#[test]
fn columns_must_say_the_truth() {
    let whole = || Crafted::new(long(b"an outline"));
    let few = "the file is damaged: ";
    for (file, reason) in [
        (
            Crafted { rows: 2, ..whole() },
            "a column has 1 rows instead of 2",
        ),
        (
            Crafted {
                values: 2,
                rows: 2,
                ..whole()
            },
            "something in it ends too early",
        ),
        (
            Crafted {
                values: 0,
                ..whole()
            },
            "a column has 0 rows instead of 1",
        ),
        (
            Crafted {
                encoding: 8,
                ..whole()
            },
            "a column has no list of its different values",
        ),
    ] {
        let error = file.error();
        assert!(error.contains(&format!("{few}{reason}")), "{error}");
    }
    for (file, reason) in [
        (
            Crafted {
                codec: 4,
                ..whole()
            },
            "the column geometry: it is compressed with Brotli, which is not known here",
        ),
        (
            Crafted {
                encoding: 4,
                ..whole()
            },
            "stored in the way 4, which is not known here",
        ),
        (
            Crafted {
                codec: 99,
                ..whole()
            },
            "compressed in the way 99, which is not known here",
        ),
        (
            Crafted {
                physical: 99,
                ..whole()
            },
            "a column has the unknown type 99",
        ),
    ] {
        let error = file.read().unwrap_err();
        assert!(error.is::<super::super::Unsupported>(), "{error:#}");
        assert!(file.error().contains(reason), "{error:#}");
    }
    let error = Crafted {
        physical: 5,
        ..whole()
    }
    .error();
    assert!(
        error.contains("the table has no column with WKB, such as geometry"),
        "{error}"
    );
}

#[test]
fn parts_of_a_file_are_read_as_if_it_was_whole() {
    let whole: Vec<u8> = (0..200).collect();
    let part = |from: usize, end: usize| (from as u64, whole[from..end].to_vec());
    let input = Input::Parts(
        200,
        vec![part(10, 20), part(20, 25), part(25, 60), part(100, 110)],
    );
    let is_there = |from: usize, end: usize| {
        [10..60, 100..110]
            .iter()
            .any(|part| part.start <= from && end <= part.end)
    };
    for from in 0..200 {
        for count in 1..60 {
            let found = input.read(from as u64, count);
            if is_there(from, from + count) {
                assert_eq!(found.unwrap()[..], whole[from..from + count]);
            } else {
                assert!(found.is_err(), "{from} {count}");
            }
        }
    }
    assert!(input.read(u64::MAX, 2).is_err());
    assert!(Input::Parts(200, Vec::new()).read(0, 1).is_err());
}

#[test]
fn random_numbers_in_all_ways_to_store_them() {
    let mut random = Random(5);
    for _ in 0..300 {
        let count = below(300, &mut random) as usize;
        let bits = below(65, &mut random) as u32;
        let numbers: Vec<i64> = (0..count)
            .map(|_| {
                (below(u64::MAX, &mut random) & u64::MAX.checked_shr(64 - bits).unwrap_or(0)) as i64
            })
            .collect();
        let plain: Vec<u8> = numbers
            .iter()
            .flat_map(|number| number.to_le_bytes())
            .collect();
        let mut sorted = vec![0; plain.len()];
        for (i, byte) in plain.iter().enumerate() {
            sorted[i % 8 * count + i / 8] = *byte;
        }
        let growth = Growth::of(0);
        for (encoding, page) in [
            (values::PLAIN, plain.clone()),
            (5, differences(&numbers, &mut random)),
            (9, sorted),
        ] {
            let physical = footer::Physical::Number(8);
            let mut found = values::Values::new(encoding, physical, &page, count, &growth).unwrap();
            for number in &numbers {
                assert_eq!(found.next().unwrap(), number.to_le_bytes());
            }
            if count > 0 {
                let few = values::Values::new(
                    encoding,
                    physical,
                    &page[..page.len() - 1],
                    count,
                    &growth,
                );
                assert!(few.is_err());
            }
        }

        // Numbers with few bits, of which many are the same.
        let width = below(33, &mut random) as usize;
        let mut small: Vec<u32> = Vec::new();
        while small.len() < count {
            let value = below(1 << width, &mut random) as u32;
            let times = if below(2, &mut random) == 0 {
                1
            } else {
                below(40, &mut random) as usize
            };
            small.resize((small.len() + times).min(count), value);
        }
        let page = runs(&small, width, &mut random);
        let mut found = Vec::new();
        let add = |value, times| {
            found.resize(found.len() + times, value);
            Ok(())
        };
        values::runs(thrift::Rest(&page), width, count, add).unwrap();
        assert_eq!(found, small);
    }
}

/// Pack numbers with so many bits each.
fn pack(numbers: impl Iterator<Item = u64>, width: usize, out: &mut Vec<u8>) {
    let mut bits = Vec::new();
    for number in numbers {
        bits.extend((0..width).map(|bit| (number >> bit & 1) as u8));
    }
    out.extend(bits.chunks(8).map(|bits| {
        let bits = bits.iter().enumerate();
        bits.map(|(place, bit)| bit << place).sum::<u8>()
    }));
}

/// Write whole numbers as their differences.
fn differences(numbers: &[i64], random: &mut Random) -> Vec<u8> {
    let (parts, size) = (
        1 + below(4, random) as usize,
        8 * (1 + below(5, random) as usize),
    );
    let mut out = Vec::new();
    for value in [parts * size, parts, numbers.len()] {
        number(value as u64, &mut out);
    }
    signed(numbers.first().copied().unwrap_or(0), &mut out);
    let steps: Vec<i64> = numbers
        .windows(2)
        .map(|pair| pair[1].wrapping_sub(pair[0]))
        .collect();
    for block in steps.chunks(parts * size) {
        let smallest = *block.iter().min().unwrap();
        signed(smallest, &mut out);
        let more = |step: &i64| step.wrapping_sub(smallest) as u64;
        let widths = |part: &[i64]| {
            let most = part.iter().map(more).max().unwrap();
            64 - most.leading_zeros() as usize
        };
        let mut all: Vec<usize> = block.chunks(size).map(widths).collect();
        // These parts have no bytes, whatever is written here.
        all.resize(parts, below(200, random) as usize);
        out.extend(all.iter().map(|width| *width as u8));
        for (part, width) in block.chunks(size).zip(all) {
            let fill = std::iter::repeat_n(0, size - part.len());
            pack(part.iter().map(more).chain(fill), width, &mut out);
        }
    }
    out
}

/// Write numbers of which many are the same, some of them in groups of eight.
fn runs(numbers: &[u32], width: usize, random: &mut Random) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = numbers;
    while let Some(first) = rest.first() {
        let same = rest.iter().take_while(|number| *number == first).count();
        if same >= 8 || below(3, random) == 0 {
            number(2 * same as u64, &mut out);
            out.extend(&first.to_le_bytes()[..width.div_ceil(8)]);
            rest = &rest[same..];
            continue;
        }
        let groups = 1 + below(4, random) as usize;
        let count = rest.len().min(8 * groups);
        number(2 * groups as u64 + 1, &mut out);
        let fill = std::iter::repeat_n(0, 8 * groups - count);
        let some = rest[..count].iter().map(|number| u64::from(*number));
        pack(some.chain(fill), width, &mut out);
        rest = &rest[count..];
    }
    out
}

#[test]
fn all_null_pages_and_flba_delta_and_hadoop_lz4_and_varints_are_checked() {
    let growth = Growth::of(0);
    // Valid empty all-null pages for RLE bool, DELTA_BINARY_PACKED, DELTA_LENGTH_BYTE_ARRAY, DELTA_BYTE_ARRAY.
    for (encoding, physical) in [
        (3, footer::Physical::Flag),
        (5, footer::Physical::Number(4)),
        (6, footer::Physical::Bytes),
        (7, footer::Physical::Bytes),
        (7, footer::Physical::Fixed(16)),
    ] {
        assert!(values::Values::new(encoding, physical, &[], 0, &growth).is_ok());
    }
    // Unsupported encoding still fails even when count == 0.
    assert!(values::Values::new(99, footer::Physical::Number(4), &[], 0, &growth).is_err());

    // DELTA_BYTE_ARRAY on FIXED_LEN_BYTE_ARRAY(4) must reject wrong reconstructed byte length.
    let mut delta_flba = Vec::new();
    let mut rng = Random(7);
    delta_flba.extend(differences(&[0], &mut rng));
    delta_flba.extend(differences(&[3], &mut rng));
    delta_flba.extend(b"abc");
    let mut vals =
        values::Values::new(7, footer::Physical::Fixed(4), &delta_flba, 1, &growth).unwrap();
    assert!(vals.next().is_err());

    // Thrift 10th varint byte > 1 must be rejected instead of truncating.
    let mut overflow = vec![0x80; 9];
    overflow.push(0x02);
    assert!(thrift::Rest(&overflow).number().is_err());

    // Snappy 5th varint byte >= 16 must be rejected.
    let snappy_bad = [0x80, 0x80, 0x80, 0x80, 0x10];
    let mut out = Vec::new();
    assert!(crate::lz::snappy(&snappy_bad, &mut out).is_err());

    // Hadoop LZ4 block split into two compressed sub-blocks decompresses cleanly.
    let sub1 = [0x40, b'a', b'b', b'c', b'd'];
    let sub2 = [0x40, b'e', b'f', b'g', b'h'];
    let mut hadoop = Vec::new();
    hadoop.extend(8_u32.to_be_bytes());
    hadoop.extend((sub1.len() as u32).to_be_bytes());
    hadoop.extend(sub1);
    hadoop.extend((sub2.len() as u32).to_be_bytes());
    hadoop.extend(sub2);
    let mut rest_buf = [0_u8; 8];
    pages::decompress(5, &hadoop, &mut rest_buf).unwrap();
    assert_eq!(&rest_buf, b"abcdefgh");

    // GeoParquet 2.0: native Parquet GEOMETRY CRS must not be clobbered when `geo` omits `crs`.
    let mut native_crs_footer = Footer {
        rows: 0,
        fields: vec![footer::Field {
            name: "geometry".into(),
            defined: 1,
            repeated: None,
            form: footer::Form::Leaf(footer::Leaf {
                number: 0,
                physical: footer::Physical::Bytes,
                meaning: footer::Meaning::Outline(Some("EPSG:32631".into()), footer::Edges::Planar),
                most_defined: 1,
                most_repeated: 0,
            }),
        }],
        groups: Vec::new(),
        notes: [(
            "geo".into(),
            r#"{"version":"2.0.0","primary_column":"geometry","columns":{"geometry":{"encoding":"WKB"}}}"#.into(),
        )]
        .into_iter()
        .collect(),
    };
    let found = outlines::Outlines::find(&native_crs_footer).unwrap();
    assert_eq!(found.crs.as_deref(), Some("EPSG:32631"));

    // Empty native Parquet GEOMETRY crs `""` defaults to OGC:CRS84 (EPSG:4326).
    native_crs_footer.notes.clear();
    if let footer::Form::Leaf(leaf) = &mut native_crs_footer.fields[0].form {
        leaf.meaning = footer::Meaning::Outline(Some(String::new()), footer::Edges::Planar);
    }
    let found = outlines::Outlines::find(&native_crs_footer).unwrap();
    assert_eq!(found.crs.as_deref(), Some("EPSG:4326"));

    // Non-leaf primary_column Struct with WKB encoding must be rejected cleanly, not panic later.
    let struct_primary = Footer {
        rows: 0,
        fields: vec![footer::Field {
            name: "geometry".into(),
            defined: 0,
            repeated: None,
            form: footer::Form::Struct(vec![]),
        }],
        groups: Vec::new(),
        notes: [(
            "geo".into(),
            r#"{"primary_column":"geometry","columns":{"geometry":{"encoding":"WKB"}}}"#.into(),
        )]
        .into_iter()
        .collect(),
    };
    assert!(outlines::Outlines::find(&struct_primary).is_err());
}
