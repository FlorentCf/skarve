//! Public, external Rust consumer. All changes are to disposable fixture copies.
use raster_engine::{skv::SkvSource, source::{SourceSpec, WindowSource}};
use serde_json::{Value, json};
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{Seek, SeekFrom, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;
use std::sync::{Barrier, atomic::AtomicBool};
use std::thread;
use std::time::{Duration, UNIX_EPOCH};

const LIMIT: usize = 32 << 20;
const IDS: [usize; 4] = [19, 0, 13, 6];
static CANCEL: AtomicBool = AtomicBool::new(false);

fn open(path: &Path) -> SkvSource {
    let spec: SourceSpec = serde_json::from_value(json!({"location":path})).unwrap();
    SkvSource::open(&spec, &CANCEL).unwrap()
}

fn restore(path: &Path, image: &[u8]) {
    if path.is_dir() {
        fs::remove_dir(path).unwrap();
    } else if path.exists() {
        fs::remove_file(path).unwrap();
    }
    fs::write(path, image).unwrap();
    File::open(path).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(1700000000)).unwrap();
}

fn modify(path: &Path, image: &[u8], change: &str) {
    let meta = fs::metadata(path).unwrap();
    let modified = meta.modified().unwrap();
    let writer = || OpenOptions::new().write(true).open(path).unwrap();
    match change {
        "overwrite" => {
            thread::sleep(Duration::from_millis(12));
            let mut f = writer();
            f.seek(SeekFrom::End(-1)).unwrap();
            f.write_all(&[image[image.len()-1] ^ 1]).unwrap();
            f.set_modified(modified).unwrap();
        }
        "mode" => {
            thread::sleep(Duration::from_millis(12));
            fs::set_permissions(path, Permissions::from_mode(0o400)).unwrap();
        }
        "replace" => {
            let other = path.with_extension("other");
            restore(&other, image);
            fs::rename(other, path).unwrap();
        }
        "append" => writer().set_len(meta.len()+1).unwrap(),
        "truncate" => writer().set_len(meta.len()-1).unwrap(),
        "unlink" => fs::remove_file(path).unwrap(),
        "directory" => {
            fs::remove_file(path).unwrap();
            fs::create_dir(path).unwrap();
        }
        _ => unreachable!(),
    }
    if matches!(change, "overwrite" | "replace" | "mode") {
        let now = fs::metadata(path).unwrap();
        assert_eq!(meta.len(), now.len());
        assert_eq!(modified, now.modified().unwrap());
        if change == "replace" {
            assert_ne!(meta.ino(), now.ino());
        } else {
            assert_ne!((meta.ctime(), meta.ctime_nsec()), (now.ctime(), now.ctime_nsec()));
        }
    }
}

fn summary(s: &SkvSource) -> bool {
    s.stored_summaries().unwrap().read_summary(0, &[0], &CANCEL).is_ok()
}

fn raw(s: &SkvSource) -> bool {
    s.read_raw_selected_window_cancellable(112, 121, 31, 24, &IDS, LIMIT, &CANCEL).is_ok()
}

fn visit(s: &SkvSource) -> Option<usize> {
    let mut called = false;
    let r = s.visit_native_tile(0, 0, &IDS, LIMIT, &CANCEL, &mut |v| {
        assert_eq!(v.len(), 4);
        called = true;
        Ok(())
    });
    let calls = r.ok().flatten().map(|m| m.raster_io_calls as usize);
    assert_eq!(called, calls.is_some());
    calls
}

fn recovery(path: &Path, image: &[u8], s: &SkvSource) -> Value {
    let invalid = s.diagnostics()["invalidated"] == true;
    restore(path, image);
    let sticky = s.verify_immutable().is_err() && s.begin_query_budget().is_err()
        && !summary(s) && !raw(s) && visit(s).is_none();
    let fresh = open(path);
    json!([invalid, sticky, fresh.verify_immutable().is_ok() && raw(&fresh) && summary(&fresh)])
}

fn mutation(path: &Path, image: &[u8], change: &str, operation: &str) -> Value {
    restore(path, image);
    let s = open(path);
    if operation != "cold" {
        assert!(summary(&s));
        assert_eq!(visit(&s), Some(4));
        assert_eq!(visit(&s), Some(0));
    }
    if operation == "transaction" {
        s.begin_verified_query(true).unwrap();
        assert!(raw(&s));
    }
    modify(path, image, change);
    let failed = match operation {
        "cold" | "warm" => visit(&s).is_none(),
        "window" => !raw(&s),
        "summary" => !summary(&s),
        "query" => s.verify_before_query().is_err(),
        "budget" => s.begin_query_budget().is_err(),
        "transaction" => s.end_verified_query().is_err(),
        _ => unreachable!(),
    };
    json!([change, operation, failed, recovery(path, image, &s)])
}

fn inside(path: &Path, image: &[u8], warm: bool, transaction: bool) -> Value {
    restore(path, image);
    let s = open(path);
    if warm {
        assert_eq!(visit(&s), Some(4));
        assert_eq!(visit(&s), Some(0));
    }
    if transaction {
        s.begin_verified_query(true).unwrap();
    }
    let mut called = false;
    let r = s.visit_native_tile(0, 0, &IDS, LIMIT, &CANCEL, &mut |_| {
        called = true;
        modify(path, image, "append");
        Ok(())
    });
    assert!(called);
    let close = if transaction { s.end_verified_query() } else { s.verify_immutable() };
    json!([warm, transaction, r.is_err(), r.ok().flatten().map(|v| v.raster_io_calls),
           close.is_err(), recovery(path, image, &s)])
}

fn concurrent(path: &Path, image: &[u8], edge: usize) -> Value {
    restore(path, image);
    let s = open(path);
    assert_eq!(visit(&s), Some(4));
    for name in ["msk", "aux.xml"] {
        fs::write(path.with_extension(format!("skv.{name}")), b"irrelevant").unwrap();
    }
    assert!(summary(&s) && raw(&s));
    assert_eq!(visit(&s), Some(0));
    let shared = &s;
    let barrier = Barrier::new(4);
    let start = &barrier;
    let nx = 527_usize.div_ceil(edge);
    let ny = 389_usize.div_ceil(edge);
    shared.begin_verified_query(true).unwrap();
    let results = thread::scope(|scope| {
        let threads: Vec<_> = (0..4).map(|id| scope.spawn(move || {
            let (mut samples, mut reads, mut visits) = (0usize, 0usize, 0usize);
            start.wait();
            for round in 0..48 {
                let t = if round % 2 == 0 { round / 2 } else { round / 2 + id } % (nx*ny);
                let (x, y) = (t % nx, t / nx);
                let m = shared.visit_native_tile(y, x, &IDS, LIMIT, &CANCEL, &mut |views| {
                    visits += 1;
                    assert_eq!(views.len(), IDS.len());
                    for (band, view) in IDS.iter().zip(views) {
                        let (w, h) = (edge.min(527-x*edge), edge.min(389-y*edge));
                        assert_eq!((w, h), (view.width, view.height));
                        for p in [0, w-1, (h-1)*w, w*h/2, w*h-1] {
                            let (col, row) = (x*edge+p%w, y*edge+p/w);
                            if (col + 3*row + 11*band) % 29 != 0 {
                                let expected = ((col*11 + row*7 + 19*band) % 241) as f32 - 120.;
                                let bytes = &view.samples_le[p*4..p*4+4];
                                assert_eq!(f32::from_le_bytes(bytes.try_into().unwrap()), expected);
                                samples += 1;
                            }
                        }
                    }
                    Ok(())
                }).unwrap().unwrap();
                reads += m.raster_io_calls as usize;
            }
            [samples, reads, visits]
        })).collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect::<Vec<_>>()
    });
    shared.end_verified_query().unwrap();
    json!(results)
}

fn main() {
    let mut results = Vec::new();
    for edge in [128, 256] {
        let image = fs::read(format!("nodata-{edge}.skv")).unwrap();
        let path = Path::new("working-copy.skv");
        let mut cases = Vec::new();
        for change in ["overwrite", "mode", "replace", "append", "truncate", "unlink", "directory"] {
            for op in ["cold", "warm", "summary", "window", "query", "budget", "transaction"] {
                cases.push(mutation(path, &image, change, op));
            }
        }
        let mut late = Vec::new();
        for warm in [false, true] {
            for transaction in [false, true] {
                late.push(inside(path, &image, warm, transaction));
            }
        }
        results.push(json!({"edge":edge, "mutations":cases, "inside":late,
                             "concurrent":concurrent(path, &image, edge)}));
    }
    println!("{}", json!(results));
}
