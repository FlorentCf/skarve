/* Skarve v0.5.0 In-Memory Raster & Apache Arrow C Data Interface ABI. Apache-2.0. */
#ifndef SKARVE_V05_H
#define SKARVE_V05_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

/* COPY: buffers are copied during registration and can be freed afterwards.
 * PINNED: buffers are read in place. The caller must keep them allocated and unchanged until a
 * `close_source` request for this source has succeeded or the engine has been dropped. A
 * `close_source` that returns an error (for example because the engine is busy) releases nothing. */
enum {
    SKARVE_MEMORY_MODE_COPY = 0,
    SKARVE_MEMORY_MODE_PINNED = 1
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

/* Statistics of many zones at once. request_json is an object with
 *   source      id of a registered raster
 *   crs         CRS of the zones
 *   statistics  names, such as "mean", "p90", "majority" or "weighted_mean"
 *   zones       GeoJSON geometries, unless the zones are passed as an Arrow array
 *   bands       numbers of the bands, from 1 (default: all)
 *   weights     number of the band that holds the weights, from 1
 *   reproject   whether the zones may be moved to the CRS of the raster (default: false)
 *   invalid     "error" (default), "null" or "repair", for zones whose outline is not clear
 *   threads     most threads to use
 * zones_array holds the zones as WKB, in an Arrow array of type binary or large_binary. It is only
 * read, and stays the property of the caller. Pass NULL for it and for zones_schema if the
 * request holds the zones.
 *
 * The result is a struct array with a row for each zone and a column of float64 for each band and
 * statistic. Missing values are null. The caller releases both structures. */
char *re_zonal_stats(
    struct Handle *handle,
    const char *request_json,
    const struct ArrowArray *zones_array,
    const struct ArrowSchema *zones_schema,
    struct ArrowArray *out_array,
    struct ArrowSchema *out_schema
);

#ifdef __cplusplus
}
#endif
#endif
