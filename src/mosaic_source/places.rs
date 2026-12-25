//! Where the files of a mosaic are on its grid.
use serde::Serialize;
use std::{collections::HashMap, ops::Range};

/// The pixels `x0..x1` and `y0..y1` of a mosaic, which one of its files has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ShardPlacement {
    pub shard_index: usize,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

impl ShardPlacement {
    pub fn width(&self) -> usize {
        self.x1 - self.x0
    }

    pub fn height(&self) -> usize {
        self.y1 - self.y0
    }

    /// The part `[x, y, width, height]` of a window that the file has.
    pub(super) fn part_of(&self, [x, y, width, height]: [usize; 4]) -> Option<[usize; 4]> {
        let (x0, y0) = (x.max(self.x0), y.max(self.y0));
        let (x1, y1) = ((x + width).min(self.x1), (y + height).min(self.y1));
        (x0 < x1 && y0 < y1).then(|| [x0, y0, x1 - x0, y1 - y0])
    }

    /// Columns and rows of the squares of an index that it touches.
    fn squares(&self, edge: usize) -> [Range<usize>; 2] {
        squares([self.x0, self.y0, self.width(), self.height()], edge)
    }
}

fn squares([x, y, width, height]: [usize; 4], edge: usize) -> [Range<usize>; 2] {
    let across = |first: usize, size: usize| first / edge..(first + size).div_ceil(edge);
    [across(x, width), across(y, height)]
}

/// Finds the files that a window touches, also if there are many.
pub(super) struct Places {
    files: Vec<ShardPlacement>,
    /// Pixels along each side of a square of the index.
    edge: usize,
    /// The files that touch a square, at its column and row.
    squares: HashMap<[usize; 2], Vec<u32>>,
}

impl Places {
    pub fn new(files: Vec<ShardPlacement>) -> Self {
        let squares_of_all = |edge: usize| -> usize {
            let count = |file: &ShardPlacement| {
                let [columns, rows] = file.squares(edge);
                columns.len() * rows.len()
            };
            files.iter().map(count).sum()
        };
        // Small squares have few files each, but large files touch many of them.
        let mut edge = 256;
        while squares_of_all(edge) > 4 * files.len() {
            edge *= 2;
        }
        let mut squares: HashMap<[usize; 2], Vec<u32>> = HashMap::new();
        for (i, file) in files.iter().enumerate() {
            let [columns, rows] = file.squares(edge);
            for row in rows {
                for column in columns.clone() {
                    squares.entry([column, row]).or_default().push(i as u32);
                }
            }
        }
        Self {
            files,
            edge,
            squares,
        }
    }

    /// The numbers of the files that touch `[x, y, width, height]`, in their order.
    pub fn within(&self, window: [usize; 4]) -> Vec<usize> {
        let touches = |i: &usize| self.files[*i].part_of(window).is_some();
        let [columns, rows] = squares(window, self.edge);
        if columns.len() * rows.len() > self.files.len() {
            return (0..self.files.len()).filter(touches).collect();
        }
        let mut found = Vec::new();
        for row in rows {
            for column in columns.clone() {
                let files = self.squares.get(&[column, row]).into_iter().flatten();
                found.extend(files.map(|&i| i as usize).filter(touches));
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }

    pub fn files(&self) -> &[ShardPlacement] {
        &self.files
    }

    /// Memory of the index.
    pub fn bytes(&self) -> usize {
        let entries: usize = self.squares.values().map(Vec::capacity).sum();
        self.files.len() * size_of::<ShardPlacement>() + self.squares.len() * 64 + entries * 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(shard_index: usize, [x0, y0, width, height]: [usize; 4]) -> ShardPlacement {
        ShardPlacement {
            shard_index,
            x0,
            y0,
            x1: x0 + width,
            y1: y0 + height,
        }
    }

    #[test]
    fn a_window_finds_the_files_that_it_touches() {
        // A large file below many small ones, some of which overlap, and one far away.
        let mut files: Vec<_> = (0..2000)
            .map(|i| place(i, [(i % 50) * 900, (i / 50) * 1000, 1000, 1000]))
            .collect();
        files.push(place(2000, [0, 0, 50_000, 45_000]));
        files.push(place(2001, [9_000_000, 9_500_000, 7, 9]));
        let places = Places::new(files.clone());
        assert!(places.squares.values().map(Vec::len).sum::<usize>() <= 4 * files.len());
        assert!(places.bytes() < 1 << 20);
        for window in [
            [0, 0, 1, 1],
            [899, 999, 1, 1],
            [899, 999, 2, 2],
            [950, 950, 100, 100],
            [30_000, 20_000, 512, 512],
            [0, 0, 50_000, 45_000],
            [0, 0, 10_000_000, 10_000_000],
            [45_100, 0, 100, 40_000],
            [60_000, 0, 1000, 1000],
            [9_000_006, 9_500_008, 100, 100],
            [9_000_007, 9_500_008, 100, 100],
        ] {
            let expected: Vec<usize> = (0..files.len())
                .filter(|&i| files[i].part_of(window).is_some())
                .collect();
            assert_eq!(places.within(window), expected, "{window:?}");
        }
        assert_eq!(places.within([899, 999, 1, 1]), [0, 2000]);
        assert_eq!(places.within([900, 999, 1, 1]), [0, 1, 2000]);
        assert_eq!(places.within([900, 1000, 1, 1]), [50, 51, 2000]);
        assert_eq!(places.within([9_000_000, 9_500_000, 7, 9]), [2001]);
    }
}
