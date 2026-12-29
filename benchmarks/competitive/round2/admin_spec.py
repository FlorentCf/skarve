"""One-host diagnostic, with d4207ab as the rc-* control on this panel only."""
VERSIONED = ("direct","auto","plan","plan-skv","rc-direct","rc-skv","rc-plan","rc-plan-skv")
RAM = ("terrio-reducer","geohalo-ram","extractrs-ram")
ORDER = {
    "primary": (*VERSIONED,"gdal-raster","gdal-feature","exact-raster","exact-feature","terrio",
                "extractrs","geohalo","burnscars","exactcover","controlledburn-rs","controlledburn-033"),
    "fixed": (*VERSIONED,"native-disk",*RAM),
}
COUNTS = dict(primary=13,fixed=21)
PREVIOUS = dict(direct="rc-direct", auto="rc-skv", plan="rc-plan", **{"plan-skv":"rc-plan-skv"})
