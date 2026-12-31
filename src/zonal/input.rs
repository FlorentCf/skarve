//! Where the zones of a query come from.
use crate::shape::Shape;
use anyhow::{Result, ensure};
use serde_json::Value;
use std::sync::atomic::AtomicBool;

/// Many zones that several threads can read.
pub(crate) trait Zones: Sync {
    fn len(&self) -> usize;
    /// Replace `shape` with a zone. Returns `false` if there is none, as for a missing geometry.
    fn read(&self, index: usize, shape: &mut Shape, cancel: &AtomicBool) -> Result<bool>;
}

/// GeoJSON geometries, or the objects that wrap WKB in a JSON request.
impl Zones for Vec<Value> {
    fn len(&self) -> usize {
        self.as_slice().len()
    }

    fn read(&self, index: usize, shape: &mut Shape, cancel: &AtomicBool) -> Result<bool> {
        let value = &self[index];
        shape.clear();
        if value.is_null() {
            return Ok(false);
        }
        *shape = Shape::from_value(value, cancel)?;
        Ok(true)
    }
}

/// Where each value of an Arrow binary array begins and ends.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Offsets<'a> {
    Small(&'a [i32]),
    Large(&'a [i64]),
}

impl Offsets<'_> {
    fn len(&self) -> usize {
        match self {
            Self::Small(offsets) => offsets.len(),
            Self::Large(offsets) => offsets.len(),
        }
    }

    fn at(&self, index: usize) -> Option<usize> {
        match self {
            Self::Small(offsets) => usize::try_from(*offsets.get(index)?).ok(),
            Self::Large(offsets) => usize::try_from(*offsets.get(index)?).ok(),
        }
    }
}

/// Storage layout behind a borrowed Arrow WKB array (`binary`, `large_binary`, or `binary_view`).
#[derive(Clone, Debug)]
enum WkbStorage<'a> {
    Offsets {
        data: &'a [u8],
        /// One more than there are zones.
        offsets: Offsets<'a>,
    },
    Views {
        views: &'a [[u8; 16]],
        variadic: Vec<&'a [u8]>,
    },
}

/// An Arrow array of WKB geometries, which is what GeoPandas, GeoParquet and DuckDB use.
#[derive(Clone, Debug)]
pub(crate) struct WkbArray<'a> {
    storage: WkbStorage<'a>,
    /// One bit per zone, from the given bit on. A zero marks a missing geometry.
    present: Option<(&'a [u8], usize)>,
}

impl<'a> WkbArray<'a> {
    pub fn new(
        data: &'a [u8],
        offsets: Offsets<'a>,
        present: Option<(&'a [u8], usize)>,
    ) -> Result<Self> {
        let count = offsets.len().saturating_sub(1);
        ensure!(
            present.is_none_or(|(bits, first)| {
                first
                    .checked_add(count)
                    .is_some_and(|n| n.div_ceil(8) <= bits.len())
            }),
            "the validity bitmap of the zones is too short"
        );
        Ok(Self {
            storage: WkbStorage::Offsets { data, offsets },
            present,
        })
    }

    pub fn from_views(
        views: &'a [[u8; 16]],
        variadic: Vec<&'a [u8]>,
        present: Option<(&'a [u8], usize)>,
    ) -> Result<Self> {
        let count = views.len();
        ensure!(
            present.is_none_or(|(bits, first)| {
                first
                    .checked_add(count)
                    .is_some_and(|n| n.div_ceil(8) <= bits.len())
            }),
            "the validity bitmap of the zones is too short"
        );
        Ok(Self {
            storage: WkbStorage::Views { views, variadic },
            present,
        })
    }
}

impl Zones for WkbArray<'_> {
    fn len(&self) -> usize {
        match &self.storage {
            WkbStorage::Offsets { offsets, .. } => offsets.len().saturating_sub(1),
            WkbStorage::Views { views, .. } => views.len(),
        }
    }

    fn read(&self, index: usize, shape: &mut Shape, cancel: &AtomicBool) -> Result<bool> {
        shape.clear();
        if let Some((bits, first)) = self.present {
            let bit = first + index;
            if bits[bit / 8] >> (bit % 8) & 1 == 0 {
                return Ok(false);
            }
        }
        let bytes = match &self.storage {
            WkbStorage::Offsets { data, offsets } => offsets
                .at(index)
                .zip(offsets.at(index + 1))
                .and_then(|(from, to)| data.get(from..to))
                .ok_or_else(|| anyhow::anyhow!("a zone lies outside the WKB buffer"))?,
            WkbStorage::Views { views, variadic } => {
                let view = views
                    .get(index)
                    .ok_or_else(|| anyhow::anyhow!("a zone lies outside the WKB view buffer"))?;
                let len = i32::from_le_bytes(view[0..4].try_into().unwrap());
                let len = usize::try_from(len)
                    .map_err(|_| anyhow::anyhow!("negative Arrow BinaryView length"))?;
                if len <= 12 {
                    &view[4..4 + len]
                } else {
                    let buf_idx = i32::from_le_bytes(view[8..12].try_into().unwrap());
                    let buf_off = i32::from_le_bytes(view[12..16].try_into().unwrap());
                    let buf_idx = usize::try_from(buf_idx)
                        .map_err(|_| anyhow::anyhow!("negative Arrow BinaryView buffer index"))?;
                    let buf_off = usize::try_from(buf_off)
                        .map_err(|_| anyhow::anyhow!("negative Arrow BinaryView buffer offset"))?;
                    let end = buf_off
                        .checked_add(len)
                        .ok_or_else(|| anyhow::anyhow!("Arrow BinaryView offset overflow"))?;
                    variadic
                        .get(buf_idx)
                        .and_then(|buf| buf.get(buf_off..end))
                        .ok_or_else(|| {
                            anyhow::anyhow!("a zone lies outside the WKB variadic buffer")
                        })?
                }
            }
        };
        if bytes.is_empty() {
            return Ok(false);
        }
        shape.read_bytes(bytes, cancel)?;
        Ok(true)
    }
}
