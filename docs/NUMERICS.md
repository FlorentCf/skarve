# Numerical contracts

## Native-grid planar fractional coverage

The ordinary polygon API intersects straight polygon edges with native raster
cells in their shared coordinate system. Each cell contributes its covered area
divided by its native cell area. A center test, all-touched selection or an
overview value is a different definition. A zone consists of the points inside
its parts and outside their holes. Zones whose area is not clear are refused, see
[Polygons](polygons.md). The engine does not implicitly reproject coordinates
(explicit polygon reprojection into the raster's native CRS is opt-in via
`reproject=true`).

Raw NoData and masks exclude a value before scale and offset. A NoData value is
first rounded to the type of the band, as in GDAL: `-9999.9` excludes the
Float32 sample closest to it. Supported finite signed values, including zero,
are retained. A band's fractional sum is the sum of normalized values times
positive coverage; support is the sum of valid coverage; the mean is their
ratio. Empty means and extrema are null; empty sums and valid support are zero.
Missing, selected and outside support remain distinct result fields rather than
being silently filled with zero values.

Min, max and the valid cell count use every pixel with positive coverage. What
rounding the corners alone could have caused does not count as coverage. This is
at most four units in the last place of a coordinate, for each edge through the
pixel: about 10⁻¹⁰ of a 10 m pixel in UTM coordinates. A corner that close to the
edge between two pixels lies on that edge.

Floating-point arithmetic normally handles coverage. If rounding could change the
area of a zone by more than 10⁻⁸ of it, because the zone is very small or thin
compared with a pixel, it is measured in rational arithmetic on the actual
binary64 input coordinates. This preserves every representable positive support,
without claiming exact real arithmetic for the user's intended decimal
coordinates. Additive state preserves compensation, including through supported
summaries and merges. Results are binary64 and can still exhibit finite-precision
rounding. Unrepresentable or unsafe requested arithmetic fails explicitly; tests
do not loosen the result definition to gain speed.

Extended reducers are explicit: stable population variance and standard
deviation, aligned weights, fixed-bin histograms, exact categorical support and
bounded inverse-CDF quantiles. A quantile uses the first value whose cumulative
effective weight reaches the requested fraction; it is not an interpolated
sample percentile (see [Quantiles](#quantiles)). Domains, alignment and budgets
are validated. Prepared summaries supply only the states they can support; other
requested statistics require original values. No implicit approximation,
unbounded spilling or silently dropped tiny support is introduced.

[Partial results](batch.md#one-zone-several-workers) merge to the same result in
any order. Compared with a single query, the last digits of variance and
standard deviation can differ. If each part has its own file, so can those of
sum, support and mean.

## Quantiles

The requested fraction counts as the decimal number you write. `0.1` is a tenth,
so it selects the first of 10 equal pixels, like NumPy's `inverted_cdf` method.

For large unweighted medians and quantiles, Skarve can count values that are
certainly too low or too high and read the undecided tiles again until the
remaining values fit in memory. The selector has a budget of up to 256 MiB.
Geometry, boundary samples and tile buffers also need memory. In a native
[`cleave` job](batch.md), the selector shares the remaining working budget
across the zones and bands. Smaller budgets can require more reads. Every
pass uses the same quantile definition.

When Skarve first counts pixels by range, it uses the high bits that the
values have in common to make the ranges narrower. If a later value widens
the range, each old bucket still falls entirely inside one new bucket.
Its exact count can move with it. Workers combine counts the same way.

Some requests have to keep all distinct values of a zone, and fail if a band has
more than 8,388,608 of them: weighted quantiles, statistics such as `majority` and
`variety`, `carve_partial`, `cleave` with an expression or a mask, and `carve` on
rasters that only GDAL can read.

`quantile_max_samples` sets a limit on the pixels of a zone instead, up to
1,000,000. A larger zone then fails.

## Selected-buffer policies

The typed API receives caller-selected values, identities and optional masks;
it does not infer a polygon, source version, overview or spatial model. Selection
is an ordered multiset: repeated indices contribute repeatedly. Windows have
matching ordered band identities and are reduced in the submitted order.

`strict_selected_v1` is the default: signed finite selected values and zero are
valid, sums use compensation, and an otherwise valid nonfinite value is an
error. `ordered_nonnegative_sum_v1` is an explicit ordered nonnegative policy:
exclude masked, raw NoData, nonfinite and negative values in that order,
preserve zero, left-fold IEEE binary64 additions from positive zero within each
band's window, then left-fold the window partial sums in supplied order. That
ordering can differ from a single flat fold and from compensated summation. It
is a numerical specification, not a guarantee that an application's complete
selection, overview, rounding or bucket logic is reproduced.

The typed interface accepts native-endian contiguous float32/float64 values in
the bindings, preserves their dtype through an owned snapshot and normalizes
scalar values when consumed. Its C ABI version and payload budgets are
explicit. See [typed buffers](TYPED_BUFFERS.md) for ownership and resource
accounting.

## Spherical policy and comparisons

`spherical_lonlat_straight_v1` is a separate opt-in source-owned policy for a
normalized EPSG:4326 nonnegative band. Its straight longitude/latitude boundary
integration and footprint fractions differ from planar cell coverage.
Unsupported spherical inputs fail instead of being routed through planar math.

Comparison engines can differ in coverage precision, summation order, weighted
quantile definitions, masks, scale handling and empty results. The public
benchmark states which fields are comparable, the oracle/tolerance used and
incompatible cases. A faster result with a different definition is not evidence
that the same computation became faster.
