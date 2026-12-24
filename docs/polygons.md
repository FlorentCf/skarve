# Polygons

Skarve measures a zone as it was drawn: every pixel counts with the share of it
that lies inside the outline. This page says which outlines are accepted.

## What a zone can be

- GeoJSON: a `Polygon`, a `MultiPolygon`, or a `GeometryCollection` that contains
  them. Points and lines in a collection have no area and are left out.
- WKB or EWKB with the same types, as bytes, hex or base64. An SRID is ignored:
  pass the CRS of the zones yourself.
- Shapely geometries and GeoPandas columns in Python.

Z and M values are ignored. The direction of rings does not matter. A zone can
have any number of parts and holes. The largest zone in one JSON request has
about 3 million corners as WKB, and half as many as GeoJSON.

Edges are straight lines in the CRS of the raster. That also holds after
`reproject`, which moves only the corners. Add corners to long edges if they
should follow a straight line in another CRS.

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

## Pixels at the edge

A corner that is within rounding error of the edge between two pixels counts as
being on that edge. A zone that was made from whole pixels therefore covers
exactly these pixels, and never a billionth of their neighbors.

Zones that are extremely small or thin, compared with a pixel, are measured in
exact arithmetic. See [Numerical contracts](NUMERICS.md).
