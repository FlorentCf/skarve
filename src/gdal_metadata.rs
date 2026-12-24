//! What GDAL knows about a raster besides its pixels. It writes that into a tag of a TIFF file, or
//! into files next to the raster.
use crate::xml::{Element, unescape};
use std::path::{Path, PathBuf};

/// What is said about a band. `None` if it is not mentioned.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct BandNotes {
    pub nodata: Option<String>,
    /// Factor and offset that turn stored numbers into values.
    pub scaling: Option<[f64; 2]>,
    pub unit: Option<String>,
    pub description: Option<String>,
    pub is_alpha: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Notes {
    pub bands: Vec<BandNotes>,
    pub crs: Option<String>,
    pub transform: Option<[f64; 6]>,
    /// Something that only GDAL can deal with.
    pub obstacle: Option<&'static str>,
}

const ANOTHER_POSITION: &str = "the raster is positioned by control points";
const COMMON_NODATA: &str = "pixels are missing if all bands have certain values";
const NO_NUMBER: &str = "the scale or offset of a band is not a number";

impl Notes {
    /// Read the metadata tag of a TIFF file with so many bands.
    pub fn from_tag(xml: &str, bands: usize) -> Self {
        let mut notes = Self {
            bands: vec![BandNotes::default(); bands],
            ..Self::default()
        };
        let Some(root) = Element::parse(xml).filter(|root| root.is("GDALMetadata")) else {
            return notes;
        };
        for item in root.all("Item") {
            // GDAL escapes the text itself, and then once more with the rest of the XML.
            let text = unescape(&item.text);
            let name = item.attribute("name").unwrap_or_default();
            let Some(sample) = item.attribute("sample") else {
                notes.see_item(name, item.attribute("domain"));
                continue;
            };
            let role = item.attribute("role").unwrap_or_default();
            let sample = sample.trim().parse::<usize>().ok();
            if let Some(band) = sample.and_then(|sample| notes.bands.get_mut(sample)) {
                if !band.set(role, &text) {
                    notes.obstacle = Some(NO_NUMBER);
                }
            }
        }
        notes
    }

    /// Read a file `.aux.xml`. GDAL ignores what is not as it should be.
    pub fn from_sidecar(xml: &str, bands: usize) -> Self {
        let mut notes = Self {
            bands: vec![BandNotes::default(); bands],
            ..Self::default()
        };
        let Some(root) = Element::parse(xml).filter(|root| root.is("PAMDataset")) else {
            return notes;
        };
        notes.crs = root.text_of("SRS").map(str::to_owned);
        notes.transform = root.text_of("GeoTransform").and_then(|text| {
            let numbers = text.split(',').map(|number| number.trim().parse().ok());
            numbers.collect::<Option<Vec<f64>>>()?.try_into().ok()
        });
        for name in ["GCPList", "GeodataXform"] {
            if root.all(name).next().is_some() {
                notes.obstacle = Some(ANOTHER_POSITION);
            }
        }
        for metadata in root.all("Metadata") {
            for item in metadata.all("MDI") {
                let name = item.attribute("key").unwrap_or_default();
                notes.see_item(name, metadata.attribute("domain"));
            }
        }
        for element in root.all("PAMRasterBand") {
            let band = element
                .attribute("band")
                .and_then(|b| b.trim().parse().ok());
            let place = band.and_then(|band: usize| band.checked_sub(1));
            let Some(band) = place.and_then(|place| notes.bands.get_mut(place)) else {
                continue;
            };
            // What was said about the same band before does not count.
            *band = BandNotes::default();
            for name in ["Scale", "Offset", "UnitType", "Description", "ColorInterp"] {
                if let Some(text) = element.text_of(name)
                    && !band.set(name, text)
                {
                    notes.obstacle = Some(NO_NUMBER);
                }
            }
            if let Some(nodata) = element.all("NoDataValue").next() {
                let bits = nodata.attribute("le_hex_equiv").and_then(from_hex);
                let text = bits.map_or_else(|| nodata.text.trim().to_owned(), |v| v.to_string());
                band.nodata = Some(text).filter(|text| !text.is_empty());
            }
        }
        notes
    }

    fn see_item(&mut self, name: &str, domain: Option<&str>) {
        if name.eq_ignore_ascii_case("NODATA_VALUES") && domain.unwrap_or_default().is_empty() {
            self.obstacle = Some(COMMON_NODATA);
        }
    }

    /// Add what `others` say. They are right if both mention the same.
    pub fn updated(self, others: Self) -> Self {
        let bands = self.bands.into_iter().zip(others.bands);
        let bands = bands.map(|(band, other)| BandNotes {
            nodata: other.nodata.or(band.nodata),
            scaling: other.scaling.or(band.scaling),
            unit: other.unit.or(band.unit),
            description: other.description.or(band.description),
            is_alpha: other.is_alpha.or(band.is_alpha),
        });
        Self {
            bands: bands.collect(),
            crs: others.crs.or(self.crs),
            transform: others.transform.or(self.transform),
            obstacle: others.obstacle.or(self.obstacle),
        }
    }
}

impl BandNotes {
    /// Returns `false` if the text must be a number and is not.
    fn set(&mut self, name: &str, text: &str) -> bool {
        let name = name.to_ascii_lowercase();
        let some_text = || Some(text.to_owned()).filter(|text| !text.is_empty());
        match name.as_str() {
            // If only one of the two is mentioned, GDAL uses the usual value for the other.
            "scale" | "offset" => {
                let Ok(number) = text.trim().parse() else {
                    return false;
                };
                let scaling = self.scaling.get_or_insert([1., 0.]);
                scaling[usize::from(name == "offset")] = number;
            }
            "unittype" => self.unit = some_text().or(self.unit.take()),
            "description" => self.description = some_text().or(self.description.take()),
            "colorinterp" if !text.eq_ignore_ascii_case("undefined") => {
                self.is_alpha = Some(text.eq_ignore_ascii_case("alpha"));
            }
            _ => {}
        }
        true
    }
}

/// The text that the metadata tag of a TIFF file has under a name for the whole raster.
pub(crate) fn item(xml: &str, name: &str) -> Option<String> {
    let root = Element::parse(xml)?;
    let mut items = root
        .all("Item")
        .filter(|item| item.attribute("sample").is_none());
    let item = items.find(|item| item.attribute("name") == Some(name))?;
    Some(unescape(&item.text))
}

/// The number with these bytes, the first of which is the lowest.
fn from_hex(text: &str) -> Option<f64> {
    let number = u64::from_str_radix(text.trim(), 16).ok();
    let number = number.filter(|_| text.trim().len() == 16)?;
    Some(f64::from_bits(number.swap_bytes()))
}

/// The file in which GDAL keeps notes about a raster.
pub(crate) fn sidecar(raster: &Path, suffix: &str) -> PathBuf {
    let mut name = raster.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}

/// Files that can say where a raster is, if it does not say so itself.
pub(crate) fn world_files(raster: &Path) -> Vec<PathBuf> {
    let extension = raster.extension().and_then(|e| e.to_str());
    let extension = extension.unwrap_or_default().to_ascii_lowercase();
    let mut names = Vec::new();
    if let (Some(first), Some(last)) = (extension.chars().next(), extension.chars().last()) {
        names.push(format!("{first}{last}w"));
        names.push(format!("{extension}w"));
    }
    names.push("wld".to_owned());
    let cases = names
        .iter()
        .flat_map(|name| [name.clone(), name.to_uppercase()]);
    cases.map(|name| raster.with_extension(name)).collect()
}

/// The affine transform in a world file. `None` if it has another content.
pub(crate) fn read_world_file(text: &str) -> Option<[f64; 6]> {
    let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    let numbers = lines
        .take(6)
        .map(|line| line.replace(',', ".").parse().ok());
    let numbers: Vec<f64> = numbers.collect::<Option<_>>()?;
    let [dx, dy_column, dx_row, dy, x, y] = numbers.try_into().ok()?;
    if (dx == 0. && dx_row == 0.) || (dy == 0. && dy_column == 0.) {
        return None;
    }
    // The file has the center of the first pixel.
    Some([
        x - 0.5 * dx - 0.5 * dx_row,
        dx,
        dx_row,
        y - 0.5 * dy_column - 0.5 * dy,
        dy_column,
        dy,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tag_describes_bands() {
        let notes = Notes::from_tag(
            "<GDALMetadata>\n  <Item name=\"SCALE\" sample=\"0\" role=\"scale\">0.5</Item>\n  \
             <Item name=\"OFFSET\" sample=\"1\" role=\"offset\">-3</Item>\n  \
             <Item name=\"x\" sample=\"1\" role=\"unittype\">a &amp;lt; b</Item>\n  \
             <Item name=\"scale\" sample=\"0\">7</Item><Item name=\"scale\">7</Item>\n  \
             <Item name=\"DESCRIPTION\" sample=\"9\" role=\"description\">none</Item>\n  \
             <Item sample='1' role='colorinterp'>Alpha</Item></GDALMetadata>",
            2,
        );
        let first = BandNotes {
            scaling: Some([0.5, 0.]),
            ..BandNotes::default()
        };
        let second = BandNotes {
            scaling: Some([1., -3.]),
            unit: Some("a < b".to_owned()),
            is_alpha: Some(true),
            ..BandNotes::default()
        };
        assert_eq!(notes.bands, [first, second]);
        assert_eq!(notes.obstacle, None);
        assert_eq!(Notes::from_tag("no XML", 1).bands, [BandNotes::default()]);
        let xml = "<GDALMetadata><Item name='a' sample='0'>1</Item><Item name='a'>2</Item>\
                   </GDALMetadata>";
        assert_eq!(item(xml, "a").as_deref(), Some("2"));
        assert_eq!(item(xml, "b"), None);
        for (item, obstacle) in [
            ("<Item name='NODATA_VALUES'>1 2</Item>", COMMON_NODATA),
            ("<Item sample='0' role='scale'>x</Item>", NO_NUMBER),
        ] {
            let notes = Notes::from_tag(&format!("<GDALMetadata>{item}</GDALMetadata>"), 1);
            assert_eq!(notes.obstacle, Some(obstacle));
        }
    }

    #[test]
    fn a_sidecar_replaces_what_the_file_says() {
        let notes = Notes {
            bands: vec![BandNotes {
                nodata: Some("5".to_owned()),
                scaling: Some([2., 1.]),
                unit: Some("m".to_owned()),
                description: Some("old".to_owned()),
                is_alpha: None,
            }],
            ..Notes::default()
        };
        // As QGIS writes it.
        let statistics = "<PAMDataset><PAMRasterBand band=\"1\"><Histograms/><Metadata>\
            <MDI key=\"STATISTICS_MAXIMUM\">11</MDI></Metadata></PAMRasterBand></PAMDataset>";
        for ignored in [
            "",
            "<PAMDataset",
            "<Other><SRS>EPSG:3857</SRS></Other>",
            statistics,
        ] {
            let same = notes.clone().updated(Notes::from_sidecar(ignored, 1));
            assert_eq!(same, notes);
        }
        let notes = notes.updated(Notes::from_sidecar(
            "<PAMDataset><SRS mapping='1,2'>EPSG:3857</SRS>\
             <GeoTransform> 1, 2, 0, 3e2, 0, -2</GeoTransform>\
             <PAMRasterBand band='1'><Scale>9</Scale></PAMRasterBand>\
             <PAMRasterBand band='2'><Scale>9</Scale></PAMRasterBand>\
             <PAMRasterBand><Scale>9</Scale></PAMRasterBand>\
             <PAMRasterBand band='1'><Offset>4</Offset><UnitType></UnitType>\
             <Description>new</Description>\
             <NoDataValue le_hex_equiv='0000000000001440'>7</NoDataValue></PAMRasterBand>\
             </PAMDataset>",
            1,
        ));
        assert_eq!(notes.crs.as_deref(), Some("EPSG:3857"));
        assert_eq!(notes.transform, Some([1., 2., 0., 300., 0., -2.]));
        let band = &notes.bands[0];
        assert_eq!(band.nodata.as_deref(), Some("5"));
        assert_eq!(band.scaling, Some([1., 4.]));
        assert_eq!(band.unit.as_deref(), Some("m"));
        assert_eq!(band.description.as_deref(), Some("new"));
    }

    #[test]
    fn world_files_have_the_center_of_the_first_pixel() {
        let transform = read_world_file("10\r\n0\r\n0\r\n-10\r\n500005\r\n5999995\r\n");
        assert_eq!(transform, Some([500_000., 10., 0., 6_000_000., 0., -10.]));
        for other in ["", "1\n2\n3", "0\n0\n0\n-1\n5\n5", "1\n0\n0\nx\n5\n5"] {
            assert_eq!(read_world_file(other), None);
        }
        let names = |raster: &str| {
            let files = world_files(Path::new(raster)).into_iter();
            files
                .map(|f| f.to_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(names("a.b.TIF")[..3], ["a.b.tfw", "a.b.TFW", "a.b.tifw"]);
        assert_eq!(names("a"), ["a.wld", "a.WLD"]);
        assert_eq!(sidecar(Path::new("a.tif"), ".msk"), Path::new("a.tif.msk"));
    }
}
