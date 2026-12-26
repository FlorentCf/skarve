//! The coordinate systems of EPSG and Esri. `scripts/crs_tables.py` makes the tables.
use super::maps::{MAPS, Values};
use std::cmp::Ordering;

static PROJECTED: &str = include_str!("projected.txt");
static GEOGRAPHIC: &str = include_str!("geographic.txt");

/// The size of the foot of the United States, and of the international one, in metres.
pub(super) const SURVEY_FOOT: f64 = 1200. / 3937.;
pub(super) const FOOT: f64 = 0.3048;

/// A system in degrees or grads.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Geographic {
    /// The number of the system that stands for all with the same datum, ellipsoid and meridian.
    pub code: u32,
    /// The number of its datum, or 0.
    pub datum: u32,
    /// Both half axes in metres.
    pub axes: (f64, f64),
    /// The prime meridian in degrees.
    pub meridian: f64,
    /// The degrees in its unit.
    pub unit: f64,
    /// Another system that definitions name for the same places.
    pub other: Option<u32>,
}

/// A map, and how its coordinates are written.
#[derive(Clone, Copy, Debug)]
pub(super) struct Projected {
    pub kind: &'static str,
    pub values: Values,
    /// The metres in its unit.
    pub unit: f64,
    /// Where x and y point.
    pub axes: [u8; 2],
}

/// A name without what every program writes differently. `scripts/crs_tables.py` does the same.
pub(super) fn plain(name: &str) -> String {
    let name = name.to_ascii_lowercase();
    let starts = ["gcs_", "d_"];
    let rest = starts.iter().find_map(|start| name.strip_prefix(start));
    let is_kept = |c: &char| c.is_ascii_alphanumeric() || *c == '+';
    rest.unwrap_or(&name).chars().filter(is_kept).collect()
}

/// The first system in degrees whose line has something, and which is right.
fn search(
    is_wanted: impl Fn(&str) -> bool,
    is_right: impl Fn(&Geographic) -> bool,
) -> Option<Geographic> {
    let lines = GEOGRAPHIC.lines().filter(|line| !line.starts_with('#'));
    let mut systems = lines.filter_map(|line| {
        let (code, line) = line.split_once(' ')?;
        let system = is_wanted(line).then(|| read_geographic(code.parse().ok()?, line));
        system.flatten()
    });
    systems.find(is_right)
}

/// A system in degrees by what it or its datum is called, as `plain` writes it.
pub(super) fn named(name: &str, is_right: impl Fn(&Geographic) -> bool) -> Option<Geographic> {
    let is_wanted = |line: &str| {
        let names = line.split(' ').nth(5).unwrap_or_default();
        names.split(',').any(|known| known == name)
    };
    (!name.is_empty())
        .then(|| search(is_wanted, is_right))
        .flatten()
}

/// A system in degrees by the number of its datum.
pub(super) fn of_datum(number: u32, is_right: impl Fn(&Geographic) -> bool) -> Option<Geographic> {
    let start = format!("{number} ");
    let is_wanted = |line: &str| line.starts_with(&start);
    (number != 0).then(|| search(is_wanted, is_right)).flatten()
}

/// What a table says about a number. The numbers are in order.
fn find(table: &'static str, code: u32) -> Option<&'static str> {
    let (mut low, mut high) = (0, table.len());
    while low < high {
        let middle = (low + high) / 2;
        let start = table[low..middle]
            .rfind('\n')
            .map_or(low, |at| low + at + 1);
        let end = table[start..].find('\n').map_or(high, |at| start + at);
        // Git may have given it the line ends of Windows.
        let line = table[start..end].trim_end();
        let order = match line.split_once(' ') {
            Some((number, rest)) if !line.starts_with('#') => {
                let order = number.parse::<u32>().ok()?.cmp(&code);
                if order == Ordering::Equal {
                    return Some(rest);
                }
                order
            }
            _ => Ordering::Less,
        };
        if order == Ordering::Less {
            low = end + 1;
        } else {
            high = start;
        }
    }
    None
}

/// A system in degrees by its number.
pub(super) fn geographic(code: u32) -> Option<Geographic> {
    let line = find(GEOGRAPHIC, code)?;
    let Some(other) = line.strip_prefix('=') else {
        return read_geographic(code, line);
    };
    let mut words = other.split(' ');
    let other = words.next()?.parse().ok()?;
    let mut system = read_geographic(other, find(GEOGRAPHIC, other)?)?;
    if let Some(unit) = words.next() {
        system.unit = unit.parse().ok()?;
    }
    Some(system)
}

fn read_geographic(code: u32, line: &'static str) -> Option<Geographic> {
    let mut words = line.split(' ');
    let datum = words.next()?.parse().ok()?;
    let mut numbers = words.by_ref().take(4).map(|word| word.parse::<f64>().ok());
    let (a, second) = (numbers.next()??, numbers.next()??);
    let (meridian, unit) = (numbers.next()??, numbers.next()??);
    Some(Geographic {
        code,
        datum,
        axes: half_axes(a, second),
        meridian,
        unit,
        // After its names.
        other: words
            .nth(1)
            .and_then(|other| other.strip_prefix('~')?.parse().ok()),
    })
}

/// Both half axes, from the longer one and either the inverse flattening, which is 0 for a
/// sphere, or the shorter one.
pub(crate) fn half_axes(a: f64, second: f64) -> (f64, f64) {
    if second == 0. {
        (a, a)
    } else if second > a / 2. {
        (a, second)
    } else {
        (a, a - a / second)
    }
}

/// The inverse flattening for both half axes, or 0 for a sphere. Without the noise in its last
/// digits, if it was made from a number with fewer of them.
pub(crate) fn inverse_flattening((a, b): (f64, f64)) -> f64 {
    if a == b {
        return 0.;
    }
    let exact = a / (a - b);
    let short = (exact * 1e9).round() / 1e9;
    if (half_axes(a, short).1 - b).abs() < 1e-8 {
        short
    } else {
        exact
    }
}

impl Geographic {
    /// The one with a code.
    pub fn of_code(code: u32) -> Option<Self> {
        geographic(code)
    }

    /// The first one with a datum, by the code of that.
    pub fn of_datum(code: u32) -> Option<Self> {
        of_datum(code, |_| true)
    }
}

/// All systems that a definition may mean by one of them, as they have other names for the same
/// places. The one that is asked for comes first.
pub(super) fn relatives(code: u32) -> Vec<u32> {
    let mut found = vec![code];
    found.extend(geographic(code).and_then(|system| system.other));
    let end = format!(" ~{code}");
    let lines = GEOGRAPHIC.lines().filter(|line| line.ends_with(&end));
    found.extend(lines.filter_map(|line| line.split(' ').next()?.parse::<u32>().ok()));
    found
}

/// The maps with a projection that are based on one of these systems in degrees: the number of each
/// one, and that of its base.
pub(super) fn maps(bases: &[u32], kind: &str) -> impl Iterator<Item = (u32, u32, Projected)> {
    PROJECTED.lines().filter_map(move |line| {
        let (code, line) = line.split_once(' ')?;
        let (base, map) = line.split_once(' ')?;
        let base = base.parse().ok().filter(|base| bases.contains(base))?;
        let is_wanted = map.strip_prefix(kind)?.starts_with(' ');
        let map = is_wanted.then(|| read_projected(line))??;
        Some((code.parse().ok()?, base, map.1))
    })
}

/// Who has given a system or a datum its number. Esri has taken some of the small ones, too.
pub(super) fn authority(number: u32) -> &'static str {
    let is_of_esri = match number {
        ..=32767 => matches!(
            number,
            2181..=2187
                | 4305
                | 20062
                | 20063
                | 24721
                | 26761..=26765
                | 26788..=26790
                | 30591
                | 30592
                | 31491..=31495
                | 31917..=31922
                | 32059
                | 32060
        ),
        number => number != 900913,
    };
    if is_of_esri { "ESRI" } else { "EPSG" }
}

/// A map by the number of its system, and the number of the system in degrees that it is based on.
pub(super) fn projected(code: u32) -> Option<(u32, Projected)> {
    let line = find(PROJECTED, code)?;
    match line.strip_prefix('=') {
        Some(other) => read_projected(find(PROJECTED, other.parse().ok()?)?),
        None => read_projected(line),
    }
}

fn read_projected(line: &'static str) -> Option<(u32, Projected)> {
    let mut words = line.split(' ');
    let base = words.next()?.parse().ok()?;
    let name = words.next()?;
    let (kind, keys) = MAPS.iter().find(|(kind, _)| *kind == name)?;
    let mut values = Values::default();
    for key in keys.split(' ') {
        *values.get_mut(key)? = words.next()?.parse().ok()?;
    }
    let unit = match words.next() {
        None => 1.,
        Some("us-ft") => SURVEY_FOOT,
        Some("ft") => FOOT,
        Some(size) => size.parse().ok()?,
    };
    let axes = words.next().map_or(Some(*b"en"), |axes| {
        <[u8; 2]>::try_from(axes.as_bytes()).ok()
    })?;
    Some((
        base,
        Projected {
            kind,
            values,
            unit,
            axes,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_can_have_the_line_ends_of_windows() {
        for table in [
            "# 3 none\n1 a\n20 b c\n300 =1\n",
            "# 3 none\r\n1 a\r\n20 b c\r\n300 =1\r\n",
        ] {
            let found = [1, 20, 300, 0, 3, 21, 301].map(|code| find(table, code));
            assert_eq!(found[..3], [Some("a"), Some("b c"), Some("=1")]);
            assert_eq!(found[3..], [None; 4]);
        }
    }
}
