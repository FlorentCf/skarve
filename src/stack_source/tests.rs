use super::*;
use crate::{
    coverage::tests::Random,
    mosaic_source::tests::{
        Access, BYTES, Image, LIVE, TILES, again, boxed, check_every_way, expected_in_view,
        random_files, random_fits,
    },
    source::RawScalarType,
};
use std::sync::atomic::{AtomicUsize, Ordering};

fn placed(file: &Image, fits: &[Fit], takes_nodata: bool) -> Placed {
    Placed {
        raster: Arc::new(again(std::slice::from_ref(file)).remove(0)),
        fits: fits.to_vec(),
        takes_nodata,
    }
}

fn failure(files: Vec<Image>) -> String {
    let stack = StackSource::new(boxed(files));
    stack.err().expect("they do not fit together").to_string()
}

#[test]
fn every_way_to_read_a_stack_gives_the_bands_of_its_rasters() {
    let mut random = Random(18);
    let (aligned, touched) = (AtomicUsize::new(0), AtomicUsize::new(0));
    for round in 0..200 {
        let count = random.int(1, 4) as usize;
        let mut files: Vec<Image> = (0..count)
            .map(|_| random_files(&mut random).swap_remove(0))
            .collect();
        if round % 5 == 0 {
            // The same file can be there twice.
            files.push(again(&files[..1]).remove(0));
        }
        let grid = Grid {
            width: random.int(1, 130) as usize,
            height: random.int(1, 90) as usize,
            ..files[0].metadata.grid.clone()
        };
        // Sometimes all of them begin at the first pixel of the grid.
        let is_aligned = random.int(0, 1) > 0;
        let places: Vec<(Vec<Fit>, bool)> = (files.iter())
            .map(|_| {
                let fits = match is_aligned {
                    true => vec![Fit::SAME],
                    false => random_fits(&mut random),
                };
                (fits, random.int(0, 2) > 0)
            })
            .collect();
        let rasters = files.iter().zip(&places);
        let rasters = rasters.map(|(file, (fits, takes_nodata))| placed(file, fits, *takes_nodata));
        let stack = StackSource::on_grid(grid.clone(), rasters.collect()).unwrap();
        assert_eq!(stack.metadata().grid, grid);
        let bands: Vec<[usize; 2]> = (files.iter().enumerate())
            .flat_map(|(i, file)| (0..file.metadata.bands.len()).map(move |band| [i, band]))
            .collect();
        assert_eq!(stack.bands, bands);
        assert_eq!(stack.metadata().bands.len(), bands.len());
        aligned.fetch_add(usize::from(stack.tile != [TILE_EDGE; 2]), Ordering::Relaxed);

        let expected = |window: [usize; 4], band: usize, nodata: &[f64]| {
            let [file, band] = bands[band];
            let (fits, takes_nodata) = &places[file];
            let nodata = if *takes_nodata { nodata } else { &[] };
            let expected = expected_in_view(&files[file], fits, window, band, nodata);
            let is_there = expected.iter().any(Option::is_some);
            touched.fetch_add(usize::from(is_there), Ordering::Relaxed);
            expected
        };
        let case = format!("round {round}, {places:?}");
        check_every_way(
            &mut random,
            &stack,
            &|band| bands[band][0],
            &expected,
            &case,
        );
    }
    let (aligned, touched) = (aligned.into_inner(), touched.into_inner());
    assert!(aligned > 10 && touched > 2000, "{aligned}, {touched}");
}

#[test]
fn a_stack_has_the_tiles_of_most_of_its_bands() {
    let image = |tile: Option<[usize; 2]>, count| {
        let access = tile.map_or(Access::Windows, |tile| Access::Tiles(tile, false));
        Image::with_bands([0, 0, 600, 500], access, count)
    };
    let tile = |images: &[(Option<[usize; 2]>, usize)]| {
        let images = images.iter().map(|&(tile, count)| image(tile, count));
        StackSource::new(boxed(images)).unwrap().tile
    };
    let [small, middle, large] = [[16, 16], [128, 256], [256, 256]].map(Some);
    // All have the same.
    assert_eq!(tile(&[(small, 1)]), [16, 16]);
    assert_eq!(tile(&[(small, 2), (small, 1)]), [16, 16]);
    assert_eq!(tile(&[(large, 1), (large, 1)]), [256, 256]);
    // Otherwise that of most bands, or the first one.
    assert_eq!(tile(&[(middle, 1), (large, 1)]), [128, 256]);
    assert_eq!(tile(&[(middle, 1), (large, 1), (large, 1)]), [256, 256]);
    assert_eq!(tile(&[(middle, 3), (large, 1), (large, 1)]), [128, 256]);
    assert_eq!(tile(&[(None, 5), (large, 1)]), [256, 256]);
    // Very small ones, and those that are nearly the whole raster, are only taken if all have them.
    assert_eq!(tile(&[(small, 5), (large, 1)]), [256, 256]);
    assert_eq!(tile(&[(small, 5), (None, 1)]), [TILE_EDGE; 2]);
    assert_eq!(tile(&[(None, 1)]), [TILE_EDGE; 2]);

    // Larger pixels make larger tiles, if these begin where others do.
    let fit = |first: i64, factor: usize| {
        let fits = vec![Fit {
            first: [first, 0],
            factor: [factor; 2],
        }];
        let raster = Arc::new(image(middle, 1)) as Arc<SharedSource>;
        let grid = Grid {
            width: 1200,
            height: 1000,
            ..raster.metadata().grid.clone()
        };
        let placed = Placed {
            raster,
            fits,
            takes_nodata: true,
        };
        StackSource::on_grid(grid, vec![placed]).unwrap().tile
    };
    assert_eq!(fit(0, 2), [256, 512]);
    assert_eq!(fit(-256, 2), [256, 512]);
    assert_eq!(fit(-128, 2), [TILE_EDGE; 2]);
    assert_eq!(fit(128, 1), [128, 256]);
}

#[test]
fn rasters_with_other_pixels_are_refused() {
    let image = |x| Image::new([x, 0, 8, 8], TILES);
    assert_eq!(failure(Vec::new()), "a stack needs a raster");
    let other = "does not have the same pixels as the first one, which a stack needs";
    assert_eq!(
        failure(vec![image(0), image(0), image(1)]),
        format!("raster 3 {other}")
    );
    let mut crs = image(0);
    crs.metadata.grid.crs = "EPSG:32632".into();
    assert_eq!(failure(vec![image(0), crs]), format!("raster 2 {other}"));
    let names = ["a.tif".into(), "b.tif".into()];
    let rasters = [image(0), image(1)].map(|image| Arc::new(image) as Arc<SharedSource>);
    let stack = StackSource::of_joined(rasters.into(), &names, &LIVE);
    let error = stack.err().unwrap().to_string();
    assert_eq!(error, format!("raster 2 (b.tif) {other}"));
    let bands = Image::with_bands([0, 0, 1, 1], TILES, MAX_BANDS);
    assert_eq!(
        failure(vec![bands, Image::new([0, 0, 1, 1], TILES)]),
        format!("a stack has 1 to {MAX_BANDS} bands")
    );
}

#[test]
fn turned_rasters_can_be_stacked() {
    let turned = || {
        let mut image = Image::new([0, 0, 8, 8], TILES).fill(|i| i as f64);
        image.metadata.grid.transform = [100., 2., 1., 200., 1., -2.];
        image
    };
    let stack = StackSource::new(boxed([turned(), turned()])).unwrap();
    let read = stack.read_selected_window_cancellable(1, 1, 2, 1, &[1, 0], BYTES, &LIVE);
    let (raster, metrics) = read.unwrap();
    assert_eq!(raster.bands[0].values, [9., 10.]);
    assert_eq!(raster.bands[1].values, [9., 10.]);
    assert_eq!(raster.grid.transform[1..3], [2., 1.]);
    assert_eq!(metrics.raster_io_calls, 2);
}

#[test]
fn only_the_rasters_with_the_wanted_bands_are_read() {
    let images = [0; 3].map(|_| Image::with_bands([0, 0, 16, 8], TILES, 2));
    let logs = images.each_ref().map(Image::log);
    let reads = || logs.each_ref().map(|log| log.take()[0]);
    let stack = StackSource::new(boxed(images)).unwrap();
    assert_eq!(stack.metadata().bands.len(), 6);
    assert_eq!(stack.native_tile_grid(), Some((8, 8)));
    let raw = stack.raw_metadata().unwrap();
    let numbers = raw.bands.iter().map(|band| band.original_band_index);
    assert_eq!(numbers.collect::<Vec<_>>(), [0, 1, 2, 3, 4, 5]);
    assert!(
        raw.bands
            .iter()
            .all(|band| band.scalar_type == RawScalarType::Int16)
    );
    for (bands, expected) in [
        (&[3][..], [0, 1, 0]),
        (&[5, 0], [1, 0, 1]),
        (&[1, 0, 2, 3], [1, 1, 0]),
    ] {
        let read = stack.visit_native_tile(0, 1, bands, BYTES, &LIVE, &mut |views: &[_]| {
            assert_eq!(views.len(), bands.len());
            Ok(())
        });
        assert_eq!(
            read.unwrap().unwrap().raster_io_calls,
            expected.iter().sum::<usize>()
        );
        assert_eq!(reads(), expected);
    }
}

#[test]
fn giant_scaled_tiles_are_capped_and_verified_queries_clean_up() {
    // A 256x256 tile scaled by 16x16 = 4096x4096 = 16M pixels (> TILE_PIXELS max 1M) must fall
    // back to TILE_EDGE instead of allocating a giant tile.
    let raster = Arc::new(Image::with_bands(
        [0, 0, 512, 512],
        Access::Tiles([256, 256], false),
        1,
    )) as Arc<SharedSource>;
    let grid = Grid {
        width: 8192,
        height: 8192,
        ..raster.metadata().grid.clone()
    };
    let placed = Placed {
        raster,
        fits: vec![Fit {
            first: [0, 0],
            factor: [16, 16],
        }],
        takes_nodata: true,
    };
    assert_eq!(
        StackSource::on_grid(grid, vec![placed]).unwrap().tile,
        [TILE_EDGE; 2]
    );

    // Wrapper around Image that tracks verified-query open/close state and simulates mid-query
    // source changes without relying on private fields of mosaic_source::tests::Log.
    struct ToggleSource {
        inner: Image,
        changed: Arc<AtomicBool>,
        verified: Arc<AtomicBool>,
    }
    impl WindowSource for ToggleSource {
        fn metadata(&self) -> &RasterMetadata {
            self.inner.metadata()
        }
        fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
            self.inner.raw_metadata()
        }
        fn verify_immutable(&self) -> Result<()> {
            ensure!(!self.changed.load(Ordering::Relaxed), "changed");
            Ok(())
        }
        fn begin_verified_query(&self, _renew: bool) -> Result<()> {
            self.verify_immutable()?;
            ensure!(
                !self.verified.swap(true, Ordering::AcqRel),
                "already verified"
            );
            Ok(())
        }
        fn end_verified_query(&self) -> Result<()> {
            ensure!(self.verified.swap(false, Ordering::AcqRel), "not verified");
            self.verify_immutable()
        }
        fn native_tile_grid(&self) -> Option<(usize, usize)> {
            self.inner.native_tile_grid()
        }
        fn scan_native_tile(
            &self,
            tile_y: usize,
            tile_x: usize,
            wanted: Wanted<'_>,
            nodata: &[f64],
            max_bytes: usize,
            cancel: &AtomicBool,
            visitor: Visitor<'_>,
        ) -> Result<Option<ReadMetrics>> {
            self.inner
                .scan_native_tile(tile_y, tile_x, wanted, nodata, max_bytes, cancel, visitor)
        }
        fn read_selected_window_cancellable(
            &self,
            x: usize,
            y: usize,
            width: usize,
            height: usize,
            bands: &[usize],
            max_bytes: usize,
            cancel: &AtomicBool,
        ) -> Result<(Raster, ReadMetrics)> {
            self.inner
                .read_selected_window_cancellable(x, y, width, height, bands, max_bytes, cancel)
        }
    }
    let make = || {
        let changed = Arc::new(AtomicBool::new(false));
        let verified = Arc::new(AtomicBool::new(false));
        let src: Box<SharedSource> = Box::new(ToggleSource {
            inner: Image::new([0, 0, 8, 8], TILES),
            changed: Arc::clone(&changed),
            verified: Arc::clone(&verified),
        });
        (src, changed, verified)
    };
    let (a, changed_a, verified_a) = make();
    let (b, changed_b, verified_b) = make();
    let stack = StackSource::new(vec![a, b]).unwrap();

    // If member 0 fails end_verified_query, member 1 must still have end_verified_query called so
    // it is not left poisoned for the next verified query.
    stack.begin_verified_query(false).unwrap();
    stack
        .visit_native_tile(0, 0, &[0, 1], BYTES, &LIVE, &mut |_: &[_]| Ok(()))
        .unwrap();
    assert!(verified_a.load(Ordering::Acquire) && verified_b.load(Ordering::Acquire));
    changed_a.store(true, Ordering::Relaxed);
    assert!(stack.end_verified_query().is_err());
    assert!(!verified_a.load(Ordering::Acquire) && !verified_b.load(Ordering::Acquire));

    // Resetting member 0 makes the stack reusable.
    changed_a.store(false, Ordering::Relaxed);
    stack.begin_verified_query(true).unwrap();
    stack.end_verified_query().unwrap();

    // If member 1 fails begin_verified_query (changed before start), member 0 must be rolled back.
    stack
        .visit_native_tile(0, 0, &[0, 1], BYTES, &LIVE, &mut |_: &[_]| Ok(()))
        .unwrap();
    changed_b.store(true, Ordering::Relaxed);
    assert!(stack.begin_verified_query(false).is_err());
    assert!(!verified_a.load(Ordering::Acquire) && !verified_b.load(Ordering::Acquire));

    // Once member 1 is clean again, starting a verified query succeeds cleanly.
    changed_b.store(false, Ordering::Relaxed);
    stack.begin_verified_query(false).unwrap();
    stack.end_verified_query().unwrap();
}
