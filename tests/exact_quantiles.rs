//! Exact quantiles must not depend on which tiles an execution path decides to skip.
use raster_engine::{
    Skarve,
    memory_source::{MemoryBandInput, MemoryStorage},
    model::Grid,
    skv::CompileOptions,
    source::RawScalarType,
};
use serde_json::{Value, json};

const PROBABILITIES: [f64; 5] = [0.05, 0.25, 0.5, 0.75, 0.95];

struct Random(u64);
impl Random {
    /// SplitMix64, mapped to `[0, 1)`.
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn grid(edge: usize) -> Grid {
    Grid {
        width: edge,
        height: edge,
        transform: [0.0, 1.0, 0.0, edge as f64, 0.0, -1.0],
        crs: "EPSG:3857".into(),
    }
}

fn polygon(points: &[(f64, f64)]) -> Value {
    let mut ring: Vec<[f64; 2]> = points.iter().map(|&(x, y)| [x, y]).collect();
    ring.push(ring[0]);
    json!({"type": "Polygon", "coordinates": [ring]})
}

fn whole(edge: usize) -> Value {
    let e = edge as f64;
    polygon(&[(0.0, 0.0), (e, 0.0), (e, e), (0.0, e)])
}

/// A star-shaped polygon with fractional boundary cells.
fn star(random: &mut Random, edge: usize) -> Value {
    let e = edge as f64;
    let (cx, cy) = (
        e * (0.4 + 0.2 * random.unit()),
        e * (0.4 + 0.2 * random.unit()),
    );
    let points: Vec<(f64, f64)> = (0..17)
        .map(|i| {
            let angle = std::f64::consts::TAU * i as f64 / 17.0;
            let radius = e * (0.18 + 0.2 * random.unit());
            (cx + radius * angle.cos(), cy + radius * angle.sin())
        })
        .collect();
    polygon(&points)
}

fn band_f32(values: &[f32]) -> MemoryBandInput {
    let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    MemoryBandInput::new(RawScalarType::Float32, MemoryStorage::owned(bytes))
}

/// The smallest whole number that reaches `p * n`, with `p` taken as its exact binary value.
fn rank(p: f64, n: usize) -> usize {
    let product = p * n as f64;
    let mut rank = product.ceil() as usize;
    if product.fract() == 0.0 && p.mul_add(n as f64, -product) > 0.0 {
        rank += 1;
    }
    rank.clamp(1, n)
}

fn quantiles(source: &mut raster_engine::Source<'_>, zone: &Value, p: &[f64]) -> Vec<f64> {
    let result = source
        .carve_with_options(zone, json!({"statistics": ["quantiles"], "quantiles": p}))
        .unwrap();
    result["bands"][0]["quantiles"]["values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect()
}

/// Compare an SKV with the unpruned in-memory result, for several probabilities and one at a time.
///
/// Leaves that straddle the target are resolved at level 0 while larger nodes are still being
/// refined. Their mass must keep counting, or those larger nodes are pruned by mistake.
fn assert_skv_matches_memory(seed: u64, noise: f64) {
    const EDGE: usize = 512;
    let mut random = Random(seed);
    let (ax, ay, phase) = (random.unit(), random.unit(), random.unit() * 6.0);
    let values: Vec<f32> = (0..EDGE * EDGE)
        .map(|i| {
            let (x, y) = ((i % EDGE) as f64 / 512.0, (i / EDGE) as f64 / 512.0);
            let smooth = (6.0 * (ax * x + ay * y) + phase).sin() * 300.0 + 800.0;
            (smooth + noise * (random.unit() - 0.5)) as f32
        })
        .collect();
    let mut sorted = values.clone();
    sorted.sort_unstable_by(f32::total_cmp);
    let zones = [
        whole(EDGE),
        star(&mut random, EDGE),
        star(&mut random, EDGE),
    ];

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("raster.skv");
    let mut engine = Skarve::new();
    let reference: Vec<Vec<f64>> = {
        let mut memory = engine
            .infuse_memory(grid(EDGE), vec![band_f32(&values)], false)
            .unwrap();
        let options = CompileOptions {
            chunk_edge: 64,
            ..Default::default()
        };
        memory.compile(path.to_str().unwrap(), &options).unwrap();
        zones
            .iter()
            .map(|zone| quantiles(&mut memory, zone, &PROBABILITIES))
            .collect()
    };
    for (p, got) in PROBABILITIES.iter().zip(&reference[0]) {
        let expected = f64::from(sorted[rank(*p, sorted.len()) - 1]);
        assert_eq!(*got, expected, "in-memory reference, p={p}");
    }
    let mut skv = engine.infuse(path.to_str().unwrap()).unwrap();
    for (zone, reference) in zones.iter().zip(&reference) {
        assert_eq!(&quantiles(&mut skv, zone, &PROBABILITIES), reference);
        // One probability at a time keeps the interval narrow and the pruning aggressive.
        for (&p, &reference) in PROBABILITIES.iter().zip(reference) {
            let got = quantiles(&mut skv, zone, &[p])[0];
            assert_eq!(got, reference, "noise {noise}, p={p}");
        }
    }
}

#[test]
fn skv_quantiles_match_memory_on_a_smooth_raster() {
    assert_skv_matches_memory(7, 0.5);
}

#[test]
fn skv_quantiles_match_memory_on_a_noisy_raster() {
    assert_skv_matches_memory(8, 40.0);
}

#[test]
fn skv_quantiles_match_memory_when_noise_dominates() {
    assert_skv_matches_memory(9, 400.0);
}

/// Above two million pixels the values are no longer all kept: tiles are read again until the
/// interval around each quantile is small enough. Check the results against the definition.
fn assert_large_zone_is_exact(edge: usize, probabilities: &[f64], values: &[f32]) {
    assert!(values.len() > 2_000_000);
    let mut engine = Skarve::new();
    let mut memory = engine
        .infuse_memory(grid(edge), vec![band_f32(values)], false)
        .unwrap();
    let got = quantiles(&mut memory, &whole(edge), probabilities);
    for (&p, got) in probabilities.iter().zip(got) {
        let below = values.iter().filter(|v| f64::from(**v) < got).count();
        let through = values.iter().filter(|v| f64::from(**v) <= got).count();
        let rank = rank(p, values.len());
        assert!(
            below < rank && rank <= through,
            "p={p} returned {got}, which has rank {below}..={through} instead of {rank}"
        );
    }
}

/// Nearly constant tiles below every quantile must be counted once, even if they are read again.
#[test]
fn a_large_zone_with_flat_and_noisy_tiles_is_exact() {
    const EDGE: usize = 2304;
    let mut random = Random(10);
    let values: Vec<f32> = (0..EDGE * EDGE)
        .map(|i| {
            let tile = (i / EDGE / 256) * (EDGE / 256) + i % EDGE / 256;
            let (low, width) = if tile < 14 { (1.0, 0.05) } else { (2.0, 998.0) };
            (low + width * random.unit()) as f32
        })
        .collect();
    assert_large_zone_is_exact(EDGE, &[0.25, 0.5, 0.75], &values);
}

/// Intervals that touch must each keep their own rank.
#[test]
fn nearby_probabilities_in_a_large_zone_are_exact() {
    const EDGE: usize = 2100;
    let mut random = Random(11);
    let values: Vec<f32> = (0..EDGE * EDGE)
        .map(|_| (1.0 + 999.0 * random.unit()) as f32)
        .collect();
    assert_large_zone_is_exact(EDGE, &[0.5, 0.52, 0.75, 0.77], &values);
}

/// Exactly half of the pixels are negative, so the median is the largest negative value.
#[test]
fn a_large_zone_split_evenly_around_zero_is_exact() {
    const EDGE: usize = 1536;
    let mut random = Random(12);
    let values: Vec<f32> = (0..EDGE * EDGE)
        .map(|i| {
            let magnitude = (1.0 + 9.0 * random.unit()) as f32;
            if i % 2 == 0 { -magnitude } else { magnitude }
        })
        .collect();
    assert_large_zone_is_exact(EDGE, &[0.5, 0.500_001], &values);
}
