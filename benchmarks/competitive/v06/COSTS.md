# How much work remains without TIFF decoding?

[Follow-up specification](FACTORS.md) · [Operation clocks and shares](export/factors.csv) · [All observations](public/next-factors) · [Competitive results](TARGETS.md)

Exploratory controls on d4207ab. The same GeoPackage, values, raw NoData, affine and CRS are used on the TIFF and decoded-array paths. The outside control shifts that grid twelve degrees north. It retains all the input polygons and must yield only empty sums. It changes the problem and cannot rank an engine.

Total is median wall time in ms. CPU is process time. Setup includes Python input handling and the native plan build. Native is the part reported by the plan itself. A construction row includes applying the new plan once and closing it. In the reuse rows an existing RAM plan sees a reopened file, already decoded pixels or a held file handle. Opening that handle and preparing the pixels or plan are outside these conditional measurements.

Each share is the median of 13 within-round time ratios. The indicated bounds are pointwise. The outside share uses the in-grid array as the baseline. All other shares use the matching TIFF operation. A small share means a large reduction. The controls include changes in source handling and memory traffic, so subtraction cannot identify time inside a particular function.

## Admin

| CPUs | Operation | Pixels | Total | CPU | Setup | Native | Apply + close | Baseline | Share | Limits | Native share |
|---:|---|---|---:|---:|---:|---:|---:|---|---:|---|---:|
| 1 | direct | tiff | 38.834 | 38.832 | — | — | — | — | — | — | — |
| 1 | direct | array | 38.687 | 38.676 | — | — | — | tiff | 0.995 | 0.9927–0.9977 | — |
| 1 | direct | outside | 18.602 | 18.602 | — | — | — | array | 0.480 | 0.4742–0.4848 | — |
| 1 | construct | tiff | 39.356 | 39.352 | 37.432 | 34.661 | 1.901 | — | — | — | — |
| 1 | construct | array | 39.071 | 39.064 | 37.493 | 34.745 | 1.579 | tiff | 0.994 | 0.9890–1.0118 | 1.003 |
| 1 | construct | outside | 19.259 | 19.254 | 18.228 | 15.365 | 1.040 | array | 0.491 | 0.4861–0.4960 | 0.443 |
| 1 | reuse | tiff | 1.772 | 1.775 | — | — | — | — | — | — | — |
| 1 | reuse | array | 1.384 | 1.387 | — | — | — | tiff | 0.749 | 0.7076–0.8861 | — |
| 1 | reuse | open | 1.128 | 1.130 | — | — | — | tiff | 0.628 | 0.5756–0.6572 | — |
| 4 | direct | tiff | 17.064 | 58.277 | — | — | — | — | — | — | — |
| 4 | direct | array | 18.602 | 62.665 | — | — | — | tiff | 1.098 | 1.0835–1.1347 | — |
| 4 | direct | outside | 9.134 | 29.207 | — | — | — | array | 0.489 | 0.4742–0.4963 | — |
| 4 | construct | tiff | 17.923 | 58.509 | 15.984 | 13.867 | 1.952 | — | — | — | — |
| 4 | construct | array | 17.635 | 58.249 | 16.048 | 13.855 | 1.633 | tiff | 0.987 | 0.9760–0.9990 | 1.003 |
| 4 | construct | outside | 9.788 | 29.934 | 8.729 | 6.569 | 1.088 | array | 0.552 | 0.5459–0.5787 | 0.478 |
| 4 | reuse | tiff | 1.821 | 1.834 | — | — | — | — | — | — | — |
| 4 | reuse | array | 1.539 | 1.604 | — | — | — | tiff | 0.856 | 0.8294–0.8991 | — |
| 4 | reuse | open | 1.102 | 1.113 | — | — | — | tiff | 0.643 | 0.5957–0.6634 | — |

## Boxes

| CPUs | Operation | Pixels | Total | CPU | Setup | Native | Apply + close | Baseline | Share | Limits | Native share |
|---:|---|---|---:|---:|---:|---:|---:|---|---:|---|---:|
| 1 | direct | tiff | 35.981 | 35.986 | — | — | — | — | — | — | — |
| 1 | direct | array | 26.608 | 26.597 | — | — | — | tiff | 0.742 | 0.7308–0.7446 | — |
| 1 | direct | outside | 6.664 | 6.660 | — | — | — | array | 0.248 | 0.2447–0.2559 | — |
| 1 | construct | tiff | 38.326 | 38.332 | 12.887 | 10.669 | 25.471 | — | — | — | — |
| 1 | construct | array | 28.608 | 28.594 | 12.111 | 9.936 | 16.451 | tiff | 0.746 | 0.7429–0.7662 | 0.929 |
| 1 | construct | outside | 7.183 | 7.160 | 3.502 | 1.364 | 3.688 | array | 0.251 | 0.2433–0.2575 | 0.137 |
| 1 | reuse | tiff | 25.423 | 25.430 | — | — | — | — | — | — | — |
| 1 | reuse | array | 16.293 | 16.284 | — | — | — | tiff | 0.638 | 0.6270–0.6519 | — |
| 1 | reuse | open | 24.331 | 24.336 | — | — | — | tiff | 0.956 | 0.9409–0.9653 | — |
| 4 | direct | tiff | 21.970 | 59.699 | — | — | — | — | — | — | — |
| 4 | direct | array | 18.042 | 49.617 | — | — | — | tiff | 0.818 | 0.7258–0.8422 | — |
| 4 | direct | outside | 5.893 | 8.788 | — | — | — | array | 0.328 | 0.3136–0.3358 | — |
| 4 | construct | tiff | 24.933 | 62.640 | 9.151 | 7.095 | 15.392 | — | — | — | — |
| 4 | construct | array | 19.241 | 46.478 | 9.033 | 6.780 | 10.183 | tiff | 0.772 | 0.7474–0.8092 | 0.975 |
| 4 | construct | outside | 6.605 | 9.159 | 2.895 | 0.817 | 3.671 | array | 0.344 | 0.3266–0.3554 | 0.120 |
| 4 | reuse | tiff | 15.580 | 40.203 | — | — | — | — | — | — | — |
| 4 | reuse | array | 9.979 | 25.782 | — | — | — | tiff | 0.636 | 0.5957–0.6557 | — |
| 4 | reuse | open | 13.165 | 32.324 | — | — | — | tiff | 0.844 | 0.6802–0.8936 | — |
