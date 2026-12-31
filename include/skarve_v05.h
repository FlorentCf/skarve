/* Skarve v0.5.0 In-Memory Raster & Apache Arrow C Data Interface ABI. Apache-2.0. */
#ifndef SKARVE_V05_H
#define SKARVE_V05_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

/* COPY: buffers are copied during registration and can be freed afterwards.
 * PINNED: buffers are read in place with BLAKE3 immutability verification. The caller must keep
 * them allocated and unchanged until a `close_source` request for this source has succeeded or
 * the engine has been dropped. A `close_source` that returns an error (for example because the
 * engine is busy) releases nothing.
 * BORROWED: zero-copy synchronous single-call view without full-buffer BLAKE3 hashing. Intended
 * only for ephemeral sources closed before returning to caller code (such as `zonal_stats` on an
 * in-memory array). Buffers must remain allocated and unmutated until the source is closed. */
enum {
    SKARVE_MEMORY_MODE_COPY = 0,
    SKARVE_MEMORY_MODE_PINNED = 1,
    SKARVE_MEMORY_MODE_BORROWED = 2
};

enum {
    SKARVE_SCALAR_BYTE = 0,
    SKARVE_SCALAR_INT8 = 1,
    SKARVE_SCALAR_UINT16 = 2,
    SKARVE_SCALAR_INT16 = 3,
    SKARVE_SCALAR_UINT32 = 4,
    SKARVE_SCALAR_INT32 = 5,
    SKARVE_SCALAR_FLOAT32 = 6,
    SKARVE_SCALAR_FLOAT64 = 7
};

typedef struct {
    const uint8_t *data;
    size_t data_len;
    size_t row_stride_bytes;
    const uint8_t *mask;
    size_t mask_len;
    size_t mask_row_stride_bytes;
    uint32_t scalar_type;
    uint32_t has_nodata;
    double nodata;
    double scale;
    double offset;
    const char *unit;
    const char *description;
} SkarveMemoryBandC;

typedef struct {
    size_t width;
    size_t height;
    double transform[6];
    const char *crs;
    const SkarveMemoryBandC *bands;
    size_t band_count;
    uint32_t mode;
    uint32_t allow_rotated;
} SkarveMemoryRasterC;

#ifndef ARROW_C_DATA_INTERFACE
#define ARROW_C_DATA_INTERFACE
struct ArrowSchema {
    const char *format;
    const char *name;
    const char *metadata;
    int64_t flags;
    int64_t n_children;
    struct ArrowSchema **children;
    struct ArrowSchema *dictionary;
    void (*release)(struct ArrowSchema *);
    void *private_data;
};

struct ArrowArray {
    int64_t length;
    int64_t null_count;
    int64_t offset;
    int64_t n_buffers;
    int64_t n_children;
    const void **buffers;
    struct ArrowArray **children;
    struct ArrowArray *dictionary;
    void (*release)(struct ArrowArray *);
    void *private_data;
};
#endif

struct Handle;

/* Free any returned JSON envelope string with re_free_string(). */
char *re_register_memory_source(
    struct Handle *handle,
    const char *id,
    const SkarveMemoryRasterC *raster
);

/* A part of a raster that the program reads itself. */
typedef struct {
    size_t x;       /* first column, from 0 */
    size_t y;       /* first row, from 0 */
    size_t width;
    size_t height;
    size_t band;    /* first band, from 0 */
    size_t bands;
    void *values;   /* for bands * height * width values: the first row of the first band, then its
                     * next row, and so on. They have the data type of these bands. */
    uint8_t *valid; /* for as many bytes, which are 0 for missing values */
    char *reason;   /* for the reason if the block cannot be read, as UTF-8 that ends with a 0 */
    size_t reason_bytes;
} SkarveBlock;

enum {
    SKARVE_BLOCK_FILLED = 1, /* values is filled */
    SKARVE_BLOCK_MASKED = 2  /* values and valid are filled */
};

/* Reads a block, and returns one of the values above. Anything else means that it failed. */
typedef int32_t (*SkarveReadBlock)(void *context, const SkarveBlock *block);

/* Open a raster that the program reads itself, block by block. Only blocks that a query needs are
 * read. description_json is an object with
 *   width, height
 *   transform   GDAL geotransform
 *   crs
 *   bands       for each band an object with data_type ("byte", "int8", "uint16", "int16",
 *               "uint32", "int32", "float32" or "float64") and, if needed, nodata, scale, offset,
 *               unit and description
 *   block       columns, rows and bands of the blocks in which the raster is stored, if there are
 *               any. What is read together consists of whole blocks if possible.
 * read is called with context, also from several threads at the same time, until the source is
 * closed or the engine is dropped. */
char *re_register_reader(
    struct Handle *handle,
    const char *id,
    const char *description_json,
    SkarveReadBlock read,
    void *context
);

/* Points that the program is asked to move from one coordinate reference system to another. */
typedef struct {
    const char *from_crs; /* as the program or the raster names them */
    const char *to_crs;   /* NULL to ask for the coordinate reference system with longitudes and
                           * latitudes in degrees that from_crs is based on */
    int32_t only_grids;   /* Not 0 if the engine knows a way itself, but none with grids. The
                           * program should only move the points if it has grids for them, and
                           * fail otherwise. Then the engine does it. */
    size_t count;   /* With 0, the only question is whether the program can do it. */
    double *x;      /* x or longitude, changed in place. A point without a place in the other CRS
                     * becomes NaN or infinite. */
    double *y;      /* y or latitude, likewise */
    char *text;     /* for the reason if the program cannot do it, or for what was asked for, as
                     * UTF-8 that ends with a 0 */
    size_t text_bytes;
} SkarvePoints;

enum {
    SKARVE_POINTS_MOVED = 1, /* all points are moved */
    SKARVE_POINTS_SAME = 2,  /* both names mean the same CRS */
    SKARVE_POINTS_NAMED = 3  /* text is the CRS that was asked for */
};

/* Moves points, and returns one of the values above. Anything else means that it failed. */
typedef int32_t (*SkarveMovePoints)(void *context, const SkarvePoints *points);

/* Ask the program when zones have to be moved to the CRS of a raster, but the engine does not know
 * one of both, or the program may have grids that tell more about the difference between their
 * datums. The engine knows the systems of EPSG and Esri itself. A build with GDAL asks that first.
 * That holds for all engines. move_points is called with context, also from several threads at the
 * same time, and must stay valid until the program ends. NULL ends it. */
void re_set_projection(SkarveMovePoints move_points, void *context);

char *re_cleave_arrow(
    struct Handle *handle,
    const char *job_json,
    struct ArrowArray *out_array,
    struct ArrowSchema *out_schema
);

char *re_cleave_arrow_wkb(
    struct Handle *handle,
    const char *job_json,
    const struct ArrowArray *zones_array,
    const struct ArrowSchema *zones_schema,
    const char *id_prefix,
    struct ArrowArray *out_array,
    struct ArrowSchema *out_schema
);

char *re_inspect_geoparquet(const char *location);

char *re_cleave_geoparquet(
    struct Handle *handle,
    const char *job_json,
    struct ArrowArray *out_array,
    struct ArrowSchema *out_schema
);

char *re_query_geoparquet(
    struct Handle *handle,
    const char *query_json,
    struct ArrowArray *out_array,
    struct ArrowSchema *out_schema
);

/* Statistics of many zones at once. request_json is an object with
 *   rasters     [{"source": "id", "name": "dem"}, ...], ids of rasters that are open. The names begin
 *               the columns of the result, and only a single raster can go without one.
 *   bands       numbers of the bands, from 1 (default: all), or an object with those of each name
 *   crs         CRS of the zones (default: that of the raster)
 *   raster_crs  CRS that all rasters are expected to have, if any
 *   statistics  names, such as "mean", "p90", "majority", "weighted_mean" or "class_weight"
 *   weights     number of the band that holds the weights, from 1, "area" for the area of each
 *               pixel on the ground, or {"source": "id", "band": 1} for another raster
 *   nodata      values that mark missing pixels, besides those that the rasters themselves name
 *   reproject   whether the zones may be moved to the CRS of the rasters (default: false)
 *   invalid     "error" (default), "null" or "repair", for zones whose outline is not clear
 *   threads     most threads to use
 *   zones       GeoJSON geometries, unless the zones are passed as an Arrow array
 *   include     names of columns that the caller puts before the statistics, which then have others
 * zones_array holds the zones as WKB or as text in GeoJSON, in an Arrow array of type binary or
 * large_binary. It is only read, and stays the property of the caller. Pass NULL for it and for zones_schema if the
 * request holds the zones.
 *
 * The result is a struct array with a row for each zone and a column of float64 for each raster,
 * band and statistic. Missing values are null. The caller releases both structures. The text is
 * {"ok": true, "result": {"rows", "touching", "invalid", "faults", "warnings"}}, with the number of
 * zones that touch a raster, that of zones without values because they are not valid, and what is
 * wrong with the first of them, or {"ok": false, "error", "refused"}. "refused" is true if the
 * request itself is wrong.
 *
 * re_call opens many rasters at once with
 *   {"op": "open_rasters", "rasters": [{"id": "a", "spec": "dem.tif"}, ...], "crs", "raster_crs",
 *    "weights": {"id": "w", "spec": "population.tif"}}
 * where spec is a path, a URL, a pattern such as "dem_*.tif" for files that together are one raster,
 * or a source specification. */
char *re_zonal_stats(
    struct Handle *handle,
    const char *request_json,
    const struct ArrowArray *zones_array,
    const struct ArrowSchema *zones_schema,
    struct ArrowArray *out_array,
    struct ArrowSchema *out_schema
);

/* Compile a reusable polygon coverage stencil bound to a target pixel grid and register it in
 * handle's session under request_json["id"]. Manage registered plans via re_call ops
 * "zonal_plan_info", "save_zonal_plan", "load_zonal_plan", and "close_zonal_plan". */
char *re_prepare_zones(
    struct Handle *handle,
    const char *request_json,
    const struct ArrowArray *zones_array,
    const struct ArrowSchema *zones_schema
);

/* Evaluate statistics against one or more open rasters with an identical pixel grid using a
 * previously prepared coverage stencil. */
char *re_zonal_stats_plan(
    struct Handle *handle,
    const char *request_json,
    struct ArrowArray *out_array,
    struct ArrowSchema *out_schema
);

/* Read the zones of a file for re_zonal_stats. request_json is
 *   {"path": "counties.geojson", "include": ["name"]}
 * with these options:
 *   path        file with GeoJSON or WKB, a GeoPackage, shapefile, FlatGeobuf or GeoParquet file,
 *               all of these in a ZIP file, or in builds with GDAL any vector format. It can also be
 *               a URL.
 *   layer       layer of a file that has several (default: the first)
 *   include     names of the properties to read, or true for all (default: none)
 *   values      false to get only the names of these properties (default: true)
 *   geometries  form of the outlines: "wkb" or "geojson" with all that the file has, such as
 *               heights, or "short" for WKB that is measured fastest and may lack some of that
 *               (default: "short")
 *   threads     most threads to use
 * The result is an array of type large_binary that can be passed to re_zonal_stats as it is. Each
 * outline is WKB, or GeoJSON if that was asked for or if a GeoJSON file has one with a fault, and a
 * missing one is null. The caller releases both structures. The text is {"ok": true, "result":
 * {"rows", "crs", "implied_crs", "columns": [{"name", "kind", "values"}, ...], "warnings"}}, or
 * {"ok": false, "error", "refused", "unsupported"}. "crs" is null if the file does not name one.
 * Then "implied_crs" says what such a file should be in, if there is a rule for that. "kind" is
 * "date" or "datetime" for a column whose texts are that, and otherwise left out. "unsupported" is
 * true if the library cannot read files like this one, although other programs may be able to. */
char *re_read_zones(
    struct Handle *handle,
    const char *request_json,
    struct ArrowArray *out_array,
    struct ArrowSchema *out_schema
);

/* Run the command line `skarve` in this process, and return its exit code. The arguments are UTF-8 on
 * Windows, and do not include the name of the program. It reads the standard input, and writes to the
 * standard output and the standard error. */
int re_main(size_t count, const char *const *arguments);

#ifdef __cplusplus
}
#endif
#endif
