# Original-file readers and prepared sum alternatives

This is a supplementary check after the [primary nine](public/next-primary).
The [previous loss list](../SPRINT.md) includes Rasterio inputs to exactextract,
row prefixes, a summed-area table and tiled GeoTIFFs. Keep these out of the
registered decisions. Reproduce the original file-to-table boundary on the
same nine tasks and the same population statistics sidecar, with 1 and 4 CPUs,
one warm-up, 13 shuffled measured rounds and a standard public hosted worker.
Keep every setting, failure and pointwise interval. Never pair times across
jobs. Use the same feature ID and answer checks, including the warm-up.

* All nine cases include both frozen objects, Direct and automatic SKV for
  d4207ab and Direct and the old default SKV for 3071aa4. Charge construction
  and first application of a TIFF or SKV plan in each round. Also run both
  exactextract strategies using GDAL and the six [Rasterio paths](../pip_readers.py)
  using Fiona, Pyogrio or Pyogrio with Arrow under the historical wheel locks.
* For seven one-band sums, measure the [row integral](../boundary_sum.py)
  made on the request window and a memory-mapped prebuilt version.
  Also check the [two-dimensional integral](../rectangles.py) with and
  without precomputation on the rectangle batch. These solve a particular
  fractional sum, with no reuse across changing values.
* Repack the three single-band TIFFs with the [existing recipe](../retile.py).
  Use Deflate, no predictor, 256 × 256 cells and no overviews. Verify every
  sample, mask, grid, type and NoData value. Query the same third copy with
  both Direct readers, a fresh TIFF plan, Terrio, exactextract, GDAL, both
  GDAL row loops, Cogzilla, exactextractr and planar terra. Include the
  on-demand row integral on this tiled input as well.
* Build each applicable index three times from the original grid, in a
  seeded shuffle together with both SKV builds. Check every round trip
  outside the clock. Use build three for all queries and charge median
  construction once to each side requiring it, including when both use
  the same tiled input. Report warm queries separately. For any comparison
  with build charges, model the first and sustained crossings using the
  matching marginal medians. A prebuilt table has to be replaced after a
  change in values. A COG conversion represents a different storage choice
  from the Direct path on the original file.

Only these paired alternatives enter this extension. Different services,
command-line startup, resident arrays, different definitions and other
grids in the prior study have separate operating conditions.
