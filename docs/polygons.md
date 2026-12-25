# Polygons

Skarve measures a zone as it was drawn: every pixel counts with the share of it
that lies inside the outline. This page says which outlines are accepted.

## What a zone can be

- GeoJSON: a `Polygon`, a `MultiPolygon`, or a `GeometryCollection` that contains
  them. Points and lines in a collection have no area and are left out.
- WKB or EWKB with the same types, as bytes, hex or base64. An SRID is ignored:
  pass the CRS of the zones yourself.
- Shapely geometries and GeoPandas columns in Python.
- Nothing: a missing outline, or an empty one of any type, such as `POINT EMPTY`.
  Its `count` is 0.

Z and M values are ignored. The direction of rings does not matter. A zone can
have any number of parts and holes. The largest zone in one JSON request has
about 3 million corners as WKB, and half as many as GeoJSON.

Edges are straight lines in the CRS of the zone. That may be a curve on the
raster: see [Zones in another CRS](#zones-in-another-crs).

## What is accepted, and what is refused

A zone is accepted if it is clear which points belong to it. That includes many
outlines that GEOS calls invalid:

- parts that share an edge, such as neighboring districts in one MultiPolygon,
- outlines and holes that touch themselves or each other,
- spikes and repeated corners,
- overlaps and gaps that come from rounding coordinates.

A zone is refused if its area can be read in two ways: an outline crosses
itself, two parts or two holes overlap, or a hole reaches outside its part. The
error names the problem and a place where it occurs:

```text
invalid polygon: two parts overlap near (500750, 5999250)
```

The limit is a billionth of the area of the zone, plus the rounding error of the
coordinates along its outline. Smaller overlaps are accepted.

To fix such a zone, use `shapely.make_valid` in Python or `ST_MakeValid` in
PostGIS. Look at the result: a tool can't know which reading was meant.

## Zones in degrees

Longitudes that differ by 360 degrees mean the same place. Climate data often run
from 0 to 360 degrees, and most zones have longitudes from -180 to 180. Both work
together, and so do zones that cross the edge of a raster around the globe: such
a zone gets pixels from both ends. A place that a raster shows twice counts once.

Corners must lie on the globe, with latitudes from -90 to 90. Longitudes may go
a bit beyond the usual ones, as in a zone from 170 to 190. An edge longer than
180 degrees is refused, because it nearly always belongs to a zone that crosses
the antimeridian and was not meant to go around the rest of the globe. Split such
a zone into two parts there, or write 181 instead of -179. If an edge really is
that long, give it a corner in between.

## Zones in another CRS

A zone in another CRS than the raster is refused, unless you allow to move it with
`reproject`. It is then moved to the CRS of the raster, and never the raster to that
of the zone, because its pixels would have to be computed anew.

An edge keeps its course. The edge from (2, 60) to (3, 60) in degrees runs along the
60th parallel, as GeoJSON defines it, and on a map in UTM the middle of that is 106
meters north of the straight line. Skarve adds as many corners as it takes, so that
no point of an outline is more than about 1/10,000 of a pixel from where it belongs.
`GeoDataFrame.to_crs` and most other tools move only the corners. If you want that,
use them before, and pass zones in the CRS of the raster.

Zones may contain a pole, cross the 180th meridian or the edge of a map, or be much
larger than the raster. That works for maps with several parts, too, and for climate
models whose grid has its own north pole. Two things to know:

- Many projections are made for one region and show nothing useful far away from it.
  The parts of a zone far away from the raster are therefore not moved. Only their
  size counts, for the share of the zone that has data.
- A zone with a corner in a place that does not exist, such as the empty corners of
  an oval map of the world, is refused.

With GDAL, zones can have any CRS that PROJ knows. Without GDAL, Skarve itself knows
longitudes and latitudes in WGS 84, its UTM zones and Web Mercator. In Python it asks
pyproj about all others, if that is installed.

## Pixels at the edge

A corner that is within rounding error of the edge between two pixels counts as
being on that edge. A zone that was made from whole pixels therefore covers
exactly these pixels, and never a billionth of their neighbors.

Zones that are extremely small or thin, compared with a pixel, are measured in
exact arithmetic. See [Numerical contracts](NUMERICS.md).
