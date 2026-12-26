# Coordinate systems

Skarve knows the coordinate systems (CRSs) of EPSG and Esri itself, more than 11,500 of them, and
understands definitions of others. This works in all languages and needs no other package: no
GDAL, no PROJ and no pyproj. Zones are only moved from one CRS to another if you allow it with
`reproject`, see [Zones in another CRS](polygons.md#zones-in-another-crs).

## What Skarve understands

- **Codes** such as `EPSG:2154`, `ESRI:54009` and `OGC:CRS84`, also as `urn:ogc:def:crs:EPSG::2154` and
  `http://www.opengis.net/def/crs/EPSG/0/2154`. Systems with heights count without them.
- **Definitions** as WKT of any version, also by Esri as in `.prj` files, as PROJJSON, and as PROJ
  strings such as `+proj=laea +lat_0=52 +lon_0=10 +ellps=GRS80`.
- **What files say in their own ways**: the keys of GeoTIFF, and the
  [grid mappings](sources-and-caching.md#zarr-stores) of climate and weather data.
- In Python, everything that `pyproj.CRS` takes, if pyproj is installed.

The parameters of a definition can be any, not only those of a known system. These projections are
supported:

| Kind | Projections |
|---|---|
| Maps of countries | Transverse Mercator (UTM, Gauss-Krüger), Lambert conformal conic, Albers, Krovak, oblique Mercator (Hotine, Laborde, Swiss), oblique stereographic, Cassini-Soldner, polyconic, Bonne, New Zealand Map Grid, Colombia Urban, Guam |
| Continents and poles | Lambert azimuthal equal-area, polar and other stereographic, azimuthal equidistant, equidistant conic, gnomonic, orthographic, two-point equidistant |
| The world | Mercator and Web Mercator, equidistant and equal-area cylindrical, sinusoidal, Mollweide, Robinson, Equal Earth, Goode's homolosine, Eckert I–VI, Winkel I, II and Tripel, Wagner IV, V and VII, Natural Earth I and II, Van der Grinten, Miller, Gall, Patterson, Times, Aitoff, Hammer, Loximuthal and a few more |
| Weather and satellites | Rotated poles, geostationary satellites, perspective from any height |

Two systems are the same if they mean the same, whatever they are called. A raster with the WKT of
ArcGIS fits zones in `EPSG:2154` if both describe that map. A definition without the name of its datum
is only taken for a known map if you let `reproject` decide.

The coordinates always have x or the longitude first, as in GeoJSON, also for systems whose
official order is another one. On Cape and Hartebeesthoek94 Lo grids, x increases westward and
y southward. Skarve recognizes both the Esri definitions (ESRI:102470–102489) and the corresponding
EPSG definitions.

Each projection has a range where its formulas apply. For example, on an ellipsoid the native
Cassini-Soldner projection rejects points more than 45° from its central meridian.

A CRS that is not understood is an error with the reason, and never a guess. Not supported are
systems that only have heights, points in space (geocentric), longitudes that count to the west, as on
some planets, and a dozen rare projections, such as Fuller's or a cube. A build with GDAL, or
Python with pyproj, asks these about a CRS that Skarve does not understand.

## How exact it is

**With the same datum**, such as from ETRS89 to a map based on it, or from WGS 84 to UTM, the
[reference tests](../src/crs/tests.rs) compare points in both directions with PROJ. They use a
tolerance of 0.03 mm for the sampled projections and 1 mm for four world maps where PROJ uses a
rounded radius. These tolerances apply to the test points. The tests also check worked examples
from IOGP, which maintains the EPSG dataset. The exceptions are [below](#where-skarve-differs-from-proj).

**With another datum**, such as from NAD27, ED50 or OSGB36 to WGS 84, nobody has an exact formula. Skarve
uses the best published parameters for the place, as PROJ does without grids. That is mostly right
to 1 to 10 meters. Where PROJ only finds the same longitude and latitude, Skarve often finds a real way
through WGS 84.

If you supply a seven-parameter Helmert transformation, the last value of `towgs84` is a scale
difference in parts per million. For example, `1.05` there corresponds to a factor of `1.00000105`
in a WKT2 `ABRIDGEDTRANSFORMATION`. Skarve exports CF grid mappings using that WKT2 convention.

Some countries publish grids that are right to centimeters. Skarve does not include them. If the build
has GDAL, or pyproj is installed, and PROJ has any grids, Skarve lets PROJ move the points between
datums. PROJ finds them in its package `proj-data`, or downloads them if `PROJ_NETWORK=ON` is set.

## Where Skarve differs from PROJ

A few entries of the public tables are wrong, and PROJ 9.9 reads some in a wrong way. Programs that use
it, such as GDAL, QGIS and GeoPandas, then put points in the wrong place. Skarve does not:

| Systems | PROJ is off by | Reason |
|---|---|---|
| Kosovo: from MGI 1901 (EPSG:3906) and its maps to KOSOVAREF01 (EPSG:9140) or WGS 84 | 1.6 km | The rotations are in another unit and convention than the dataset says. Read correctly, they agree with those for Serbia and North Macedonia to a meter |
| Thailand: from Indian 1975 (EPSG:4240, 24047 and 24048) to WGS 84 | 190 m | One of four sets of parameters contradicts the other three |
| Belgium: EPSG:31300 | 750 m | PROJ leaves out a small rotation that is part of this projection. EPSG:31370, the same map in another notation, is not affected |
| San Francisco: EPSG:6996 and 6997 | the whole city | The scale has the wrong unit, so that all points fall on one. EPSG:7131 and 7132 are the same maps |
| The world: Van der Grinten (ESRI:54029 and 53029) | kilometers, less than 1° from the middle of the map | The formulas in PROJ lose their digits there |

`scripts/crs_tables.py` makes the tables of Skarve from the database of PROJ, and has the details.
The [notices](../THIRD_PARTY.md) name the owners of the data.
