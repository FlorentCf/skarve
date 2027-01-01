/*
 * Thin C11 bridge between DuckDB's stable C Extension API (v1.5.6) and the
 * Rust Skarve extension core (extensions/duckdb/src/lib.rs).
 *
 * All raster I/O, geometry parsing, CRS checking, exact fractional coverage,
 * and resource accounting live in Rust (`raster_engine`).
 */

#include "duckdb_extension.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

DUCKDB_EXTENSION_GLOBAL

/* ---------- Opaque Rust handles & shared FFI types ---------- */

typedef struct SkdRasterInfo SkdRasterInfo;
typedef struct SkdZonalTable SkdZonalTable;
typedef struct SkdScalarBind SkdScalarBind;
typedef struct SkdScalarState SkdScalarState;

enum {
    SKD_COL_BIGINT = 0,
    SKD_COL_DOUBLE = 1,
    SKD_COL_BOOLEAN = 2,
    SKD_COL_VARCHAR = 3
};

typedef struct {
    const char *zones;
    const char *raster;
    const char *stats;      /* nullable */
    const char *bands;      /* nullable */
    const char *include;    /* nullable */
    const char *crs;        /* nullable */
    const char *raster_crs; /* nullable */
    bool has_reproject;
    bool reproject;
    bool has_nodata;
    double nodata;
    const char *weights;    /* nullable */
    const char *invalid;    /* nullable */
    bool has_threads;
    int64_t threads;
} SkdZonalStatsParams;

/* ---------- Rust FFI exports (defined in src/lib.rs) ---------- */

extern void skd_free_string(char *ptr);
extern const char *skd_version_str(void);

extern SkdRasterInfo *skd_raster_info_bind(const char *raster, char **err_out);
extern void skd_raster_info_free(SkdRasterInfo *info);
extern size_t skd_raster_info_rows(const SkdRasterInfo *info);
extern bool skd_raster_info_cell_str(const SkdRasterInfo *info, size_t row, size_t col,
                                     const char **ptr_out, size_t *len_out);
extern bool skd_raster_info_cell_i64(const SkdRasterInfo *info, size_t row, size_t col,
                                     int64_t *val_out);
extern bool skd_raster_info_cell_f64(const SkdRasterInfo *info, size_t row, size_t col,
                                     double *val_out);

extern SkdZonalTable *skd_zonal_stats_bind(const SkdZonalStatsParams *params, char **err_out);
extern void skd_zonal_stats_free(SkdZonalTable *table);
extern size_t skd_zonal_stats_rows(const SkdZonalTable *table);
extern size_t skd_zonal_stats_cols(const SkdZonalTable *table);
extern const char *skd_zonal_stats_col_name(const SkdZonalTable *table, size_t col);
extern uint32_t skd_zonal_stats_col_kind(const SkdZonalTable *table, size_t col);
extern bool skd_zonal_stats_cell_i64(const SkdZonalTable *table, size_t row, size_t col,
                                     int64_t *val_out);
extern bool skd_zonal_stats_cell_f64(const SkdZonalTable *table, size_t row, size_t col,
                                     double *val_out);
extern bool skd_zonal_stats_cell_bool(const SkdZonalTable *table, size_t row, size_t col,
                                      bool *val_out);
extern bool skd_zonal_stats_cell_str(const SkdZonalTable *table, size_t row, size_t col,
                                     const char **ptr_out, size_t *len_out);

extern SkdScalarBind *skd_scalar_bind(const char *raster,
                                      const char *geom_crs,
                                      const char *explicit_crs,
                                      bool has_reproject,
                                      bool reproject,
                                      bool has_band,
                                      int64_t band,
                                      const char *stats_csv,
                                      char **err_out);
extern void *skd_scalar_bind_copy(void *data);
extern void skd_scalar_bind_free(void *data);

extern SkdScalarState *skd_scalar_init(const SkdScalarBind *bind, char **err_out);
extern void skd_scalar_state_free(void *state);

extern bool skd_scalar_eval_struct(SkdScalarState *state,
                                   size_t count,
                                   const uint8_t *const *wkb_ptrs,
                                   const size_t *wkb_lens,
                                   double *out_count,
                                   uint8_t *valid_count,
                                   double *out_coverage,
                                   uint8_t *valid_coverage,
                                   double *out_sum,
                                   uint8_t *valid_sum,
                                   double *out_mean,
                                   uint8_t *valid_mean,
                                   double *out_min,
                                   uint8_t *valid_min,
                                   double *out_max,
                                   uint8_t *valid_max,
                                   char **err_out);

extern bool skd_scalar_eval_json(SkdScalarState *state,
                                 size_t count,
                                 const uint8_t *const *wkb_ptrs,
                                 const size_t *wkb_lens,
                                 char **out_jsons,
                                 char **err_out);

/* ---------- Helpers ---------- */

typedef struct {
    size_t offset;
} CursorState;

static void destroy_cursor_state(void *ptr) {
    free(ptr);
}

static void set_vector_null(duckdb_vector vec, idx_t row) {
    duckdb_vector_ensure_validity_writable(vec);
    uint64_t *validity = duckdb_vector_get_validity(vec);
    duckdb_validity_set_row_invalid(validity, row);
}

static char *dup_named_varchar(duckdb_bind_info info, const char *name) {
    duckdb_value val = duckdb_bind_get_named_parameter(info, name);
    if (!val) {
        return NULL;
    }
    char *res = NULL;
    if (!duckdb_is_null_value(val)) {
        res = duckdb_get_varchar(val);
    }
    duckdb_destroy_value(&val);
    return res;
}

static bool get_named_bool(duckdb_bind_info info, const char *name, bool *out) {
    duckdb_value val = duckdb_bind_get_named_parameter(info, name);
    if (!val) {
        return false;
    }
    bool present = false;
    if (!duckdb_is_null_value(val)) {
        *out = duckdb_get_bool(val);
        present = true;
    }
    duckdb_destroy_value(&val);
    return present;
}

static bool get_named_double(duckdb_bind_info info, const char *name, double *out) {
    duckdb_value val = duckdb_bind_get_named_parameter(info, name);
    if (!val) {
        return false;
    }
    bool present = false;
    if (!duckdb_is_null_value(val)) {
        *out = duckdb_get_double(val);
        present = true;
    }
    duckdb_destroy_value(&val);
    return present;
}

static bool get_named_i64(duckdb_bind_info info, const char *name, int64_t *out) {
    duckdb_value val = duckdb_bind_get_named_parameter(info, name);
    if (!val) {
        return false;
    }
    bool present = false;
    if (!duckdb_is_null_value(val)) {
        *out = duckdb_get_int64(val);
        present = true;
    }
    duckdb_destroy_value(&val);
    return present;
}

static bool fold_scalar_arg(duckdb_bind_info info, duckdb_client_context ctx, idx_t idx,
                            const char *arg_name, duckdb_value *out_val) {
    *out_val = NULL;
    duckdb_expression expr = duckdb_scalar_function_bind_get_argument(info, idx);
    if (!expr) {
        duckdb_scalar_function_bind_set_error(info, "missing scalar argument");
        return false;
    }
    if (!duckdb_expression_is_foldable(expr)) {
        duckdb_destroy_expression(&expr);
        char msg[160];
        snprintf(msg, sizeof(msg), "skarve: argument '%s' must be a constant expression", arg_name);
        duckdb_scalar_function_bind_set_error(info, msg);
        return false;
    }
    duckdb_value folded = NULL;
    duckdb_error_data err = duckdb_expression_fold(ctx, expr, &folded);
    duckdb_destroy_expression(&expr);
    if (err) {
        bool has_err = duckdb_error_data_has_error(err);
        if (has_err) {
            const char *m = duckdb_error_data_message(err);
            duckdb_scalar_function_bind_set_error(info, m ? m : "failed to fold argument");
            duckdb_destroy_error_data(&err);
            if (folded) {
                duckdb_destroy_value(&folded);
            }
            return false;
        }
        duckdb_destroy_error_data(&err);
    }
    *out_val = folded;
    return true;
}

/* ============================================================================
 * 1. Scalar function: skarve_version() -> VARCHAR
 * ============================================================================ */

static void skarve_version_exec(duckdb_function_info info, duckdb_data_chunk input,
                                duckdb_vector output) {
    (void)info;
    idx_t count = duckdb_data_chunk_get_size(input);
    const char *ver = skd_version_str();
    size_t ver_len = strlen(ver);
    for (idx_t i = 0; i < count; i++) {
        duckdb_vector_assign_string_element_len(output, i, ver, ver_len);
    }
}

static bool register_skarve_version(duckdb_connection conn) {
    duckdb_scalar_function fn = duckdb_create_scalar_function();
    duckdb_scalar_function_set_name(fn, "skarve_version");
    duckdb_logical_type varchar_t = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
    duckdb_scalar_function_set_return_type(fn, varchar_t);
    duckdb_destroy_logical_type(&varchar_t);
    duckdb_scalar_function_set_function(fn, skarve_version_exec);
    duckdb_state st = duckdb_register_scalar_function(conn, fn);
    duckdb_destroy_scalar_function(&fn);
    return st == DuckDBSuccess;
}

/* ============================================================================
 * 2. Table function: skarve_raster_info(raster VARCHAR)
 * ============================================================================ */

static void raster_info_bind(duckdb_bind_info info) {
    duckdb_value v_raster = duckdb_bind_get_parameter(info, 0);
    if (!v_raster || duckdb_is_null_value(v_raster)) {
        if (v_raster) {
            duckdb_destroy_value(&v_raster);
        }
        duckdb_bind_set_error(info, "skarve_raster_info: raster path must not be NULL");
        return;
    }
    char *raster = duckdb_get_varchar(v_raster);
    duckdb_destroy_value(&v_raster);

    char *err = NULL;
    SkdRasterInfo *table = skd_raster_info_bind(raster, &err);
    duckdb_free(raster);
    if (!table) {
        duckdb_bind_set_error(info, err ? err : "skarve_raster_info failed");
        skd_free_string(err);
        return;
    }

    static const char *COL_NAMES[19] = {
        "location", "format", "width", "height", "band_count", "crs",
        "pixel_width", "pixel_height", "min_x", "min_y", "max_x", "max_y",
        "band", "scalar_type", "nodata", "scale", "offset", "unit", "description"
    };
    static const duckdb_type COL_TYPES[19] = {
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT,
        DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE,
        DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE,
        DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE,
        DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR
    };
    for (size_t c = 0; c < 19; c++) {
        duckdb_logical_type lt = duckdb_create_logical_type(COL_TYPES[c]);
        duckdb_bind_add_result_column(info, COL_NAMES[c], lt);
        duckdb_destroy_logical_type(&lt);
    }

    duckdb_bind_set_cardinality(info, (idx_t)skd_raster_info_rows(table), true);
    duckdb_bind_set_bind_data(info, table, (duckdb_delete_callback_t)skd_raster_info_free);
}

static void single_thread_cursor_init(duckdb_init_info info) {
    CursorState *state = (CursorState *)calloc(1, sizeof(CursorState));
    if (!state) {
        duckdb_init_set_error(info, "out of memory allocating scan cursor");
        return;
    }
    duckdb_init_set_max_threads(info, 1);
    duckdb_init_set_init_data(info, state, destroy_cursor_state);
}

static void raster_info_exec(duckdb_function_info info, duckdb_data_chunk output) {
    const SkdRasterInfo *table = (const SkdRasterInfo *)duckdb_function_get_bind_data(info);
    CursorState *cursor = (CursorState *)duckdb_function_get_init_data(info);
    size_t total = skd_raster_info_rows(table);
    if (cursor->offset >= total) {
        duckdb_data_chunk_set_size(output, 0);
        return;
    }
    size_t cap = (size_t)duckdb_vector_size();
    size_t n = total - cursor->offset;
    if (n > cap) {
        n = cap;
    }

    static const uint32_t COL_KINDS[19] = {
        SKD_COL_VARCHAR, SKD_COL_VARCHAR, SKD_COL_BIGINT, SKD_COL_BIGINT,
        SKD_COL_BIGINT, SKD_COL_VARCHAR, SKD_COL_DOUBLE, SKD_COL_DOUBLE,
        SKD_COL_DOUBLE, SKD_COL_DOUBLE, SKD_COL_DOUBLE, SKD_COL_DOUBLE,
        SKD_COL_BIGINT, SKD_COL_VARCHAR, SKD_COL_DOUBLE, SKD_COL_DOUBLE,
        SKD_COL_DOUBLE, SKD_COL_VARCHAR, SKD_COL_VARCHAR
    };

    for (size_t c = 0; c < 19; c++) {
        duckdb_vector vec = duckdb_data_chunk_get_vector(output, (idx_t)c);
        if (COL_KINDS[c] == SKD_COL_BIGINT) {
            int64_t *dst = (int64_t *)duckdb_vector_get_data(vec);
            for (size_t i = 0; i < n; i++) {
                int64_t v = 0;
                if (skd_raster_info_cell_i64(table, cursor->offset + i, c, &v)) {
                    dst[i] = v;
                } else {
                    set_vector_null(vec, (idx_t)i);
                }
            }
        } else if (COL_KINDS[c] == SKD_COL_DOUBLE) {
            double *dst = (double *)duckdb_vector_get_data(vec);
            for (size_t i = 0; i < n; i++) {
                double v = 0.0;
                if (skd_raster_info_cell_f64(table, cursor->offset + i, c, &v)) {
                    dst[i] = v;
                } else {
                    set_vector_null(vec, (idx_t)i);
                }
            }
        } else {
            for (size_t i = 0; i < n; i++) {
                const char *ptr = NULL;
                size_t len = 0;
                if (skd_raster_info_cell_str(table, cursor->offset + i, c, &ptr, &len)) {
                    duckdb_vector_assign_string_element_len(vec, (idx_t)i, ptr, (idx_t)len);
                } else {
                    set_vector_null(vec, (idx_t)i);
                }
            }
        }
    }

    cursor->offset += n;
    duckdb_data_chunk_set_size(output, (idx_t)n);
}

static bool register_skarve_raster_info(duckdb_connection conn) {
    duckdb_table_function tf = duckdb_create_table_function();
    duckdb_table_function_set_name(tf, "skarve_raster_info");
    duckdb_logical_type varchar_t = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
    duckdb_table_function_add_parameter(tf, varchar_t);
    duckdb_destroy_logical_type(&varchar_t);
    duckdb_table_function_set_bind(tf, raster_info_bind);
    duckdb_table_function_set_init(tf, single_thread_cursor_init);
    duckdb_table_function_set_function(tf, raster_info_exec);
    duckdb_state st = duckdb_register_table_function(conn, tf);
    duckdb_destroy_table_function(&tf);
    return st == DuckDBSuccess;
}

/* ============================================================================
 * 3. Table function: skarve_zonal_stats(zones, raster, named params...)
 * ============================================================================ */

static void zonal_stats_bind(duckdb_bind_info info) {
    duckdb_value v_zones = duckdb_bind_get_parameter(info, 0);
    duckdb_value v_raster = duckdb_bind_get_parameter(info, 1);
    if (!v_zones || duckdb_is_null_value(v_zones) || !v_raster || duckdb_is_null_value(v_raster)) {
        if (v_zones) {
            duckdb_destroy_value(&v_zones);
        }
        if (v_raster) {
            duckdb_destroy_value(&v_raster);
        }
        duckdb_bind_set_error(info, "skarve_zonal_stats: zones and raster paths must not be NULL");
        return;
    }

    char *zones = duckdb_get_varchar(v_zones);
    char *raster = duckdb_get_varchar(v_raster);
    duckdb_destroy_value(&v_zones);
    duckdb_destroy_value(&v_raster);

    char *stats = dup_named_varchar(info, "stats");
    char *bands = dup_named_varchar(info, "bands");
    char *include = dup_named_varchar(info, "include");
    char *crs = dup_named_varchar(info, "crs");
    char *raster_crs = dup_named_varchar(info, "raster_crs");
    char *weights = dup_named_varchar(info, "weights");
    char *invalid = dup_named_varchar(info, "invalid");

    SkdZonalStatsParams params;
    memset(&params, 0, sizeof(params));
    params.zones = zones;
    params.raster = raster;
    params.stats = stats;
    params.bands = bands;
    params.include = include;
    params.crs = crs;
    params.raster_crs = raster_crs;
    params.weights = weights;
    params.invalid = invalid;
    params.has_reproject = get_named_bool(info, "reproject", &params.reproject);
    params.has_nodata = get_named_double(info, "nodata", &params.nodata);
    params.has_threads = get_named_i64(info, "threads", &params.threads);

    char *err = NULL;
    SkdZonalTable *table = skd_zonal_stats_bind(&params, &err);

    duckdb_free(zones);
    duckdb_free(raster);
    if (stats) duckdb_free(stats);
    if (bands) duckdb_free(bands);
    if (include) duckdb_free(include);
    if (crs) duckdb_free(crs);
    if (raster_crs) duckdb_free(raster_crs);
    if (weights) duckdb_free(weights);
    if (invalid) duckdb_free(invalid);

    if (!table) {
        duckdb_bind_set_error(info, err ? err : "skarve_zonal_stats failed");
        skd_free_string(err);
        return;
    }

    size_t ncols = skd_zonal_stats_cols(table);
    for (size_t c = 0; c < ncols; c++) {
        const char *name = skd_zonal_stats_col_name(table, c);
        uint32_t kind = skd_zonal_stats_col_kind(table, c);
        duckdb_type dt = DUCKDB_TYPE_DOUBLE;
        if (kind == SKD_COL_BIGINT) dt = DUCKDB_TYPE_BIGINT;
        else if (kind == SKD_COL_BOOLEAN) dt = DUCKDB_TYPE_BOOLEAN;
        else if (kind == SKD_COL_VARCHAR) dt = DUCKDB_TYPE_VARCHAR;
        duckdb_logical_type lt = duckdb_create_logical_type(dt);
        duckdb_bind_add_result_column(info, name, lt);
        duckdb_destroy_logical_type(&lt);
    }

    duckdb_bind_set_cardinality(info, (idx_t)skd_zonal_stats_rows(table), true);
    duckdb_bind_set_bind_data(info, table, (duckdb_delete_callback_t)skd_zonal_stats_free);
}

static void zonal_stats_exec(duckdb_function_info info, duckdb_data_chunk output) {
    const SkdZonalTable *table = (const SkdZonalTable *)duckdb_function_get_bind_data(info);
    CursorState *cursor = (CursorState *)duckdb_function_get_init_data(info);
    size_t total = skd_zonal_stats_rows(table);
    if (cursor->offset >= total) {
        duckdb_data_chunk_set_size(output, 0);
        return;
    }
    size_t cap = (size_t)duckdb_vector_size();
    size_t n = total - cursor->offset;
    if (n > cap) {
        n = cap;
    }

    size_t ncols = skd_zonal_stats_cols(table);
    for (size_t c = 0; c < ncols; c++) {
        duckdb_vector vec = duckdb_data_chunk_get_vector(output, (idx_t)c);
        uint32_t kind = skd_zonal_stats_col_kind(table, c);
        if (kind == SKD_COL_BIGINT) {
            int64_t *dst = (int64_t *)duckdb_vector_get_data(vec);
            for (size_t i = 0; i < n; i++) {
                int64_t v = 0;
                if (skd_zonal_stats_cell_i64(table, cursor->offset + i, c, &v)) {
                    dst[i] = v;
                } else {
                    set_vector_null(vec, (idx_t)i);
                }
            }
        } else if (kind == SKD_COL_DOUBLE) {
            double *dst = (double *)duckdb_vector_get_data(vec);
            for (size_t i = 0; i < n; i++) {
                double v = 0.0;
                if (skd_zonal_stats_cell_f64(table, cursor->offset + i, c, &v)) {
                    dst[i] = v;
                } else {
                    set_vector_null(vec, (idx_t)i);
                }
            }
        } else if (kind == SKD_COL_BOOLEAN) {
            bool *dst = (bool *)duckdb_vector_get_data(vec);
            for (size_t i = 0; i < n; i++) {
                bool v = false;
                if (skd_zonal_stats_cell_bool(table, cursor->offset + i, c, &v)) {
                    dst[i] = v;
                } else {
                    set_vector_null(vec, (idx_t)i);
                }
            }
        } else {
            for (size_t i = 0; i < n; i++) {
                const char *ptr = NULL;
                size_t len = 0;
                if (skd_zonal_stats_cell_str(table, cursor->offset + i, c, &ptr, &len)) {
                    duckdb_vector_assign_string_element_len(vec, (idx_t)i, ptr, (idx_t)len);
                } else {
                    set_vector_null(vec, (idx_t)i);
                }
            }
        }
    }

    cursor->offset += n;
    duckdb_data_chunk_set_size(output, (idx_t)n);
}

static bool register_skarve_zonal_stats(duckdb_connection conn) {
    duckdb_table_function tf = duckdb_create_table_function();
    duckdb_table_function_set_name(tf, "skarve_zonal_stats");

    duckdb_logical_type varchar_t = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
    duckdb_logical_type bool_t = duckdb_create_logical_type(DUCKDB_TYPE_BOOLEAN);
    duckdb_logical_type double_t = duckdb_create_logical_type(DUCKDB_TYPE_DOUBLE);
    duckdb_logical_type bigint_t = duckdb_create_logical_type(DUCKDB_TYPE_BIGINT);

    duckdb_table_function_add_parameter(tf, varchar_t); /* zones */
    duckdb_table_function_add_parameter(tf, varchar_t); /* raster */

    duckdb_table_function_add_named_parameter(tf, "stats", varchar_t);
    duckdb_table_function_add_named_parameter(tf, "bands", varchar_t);
    duckdb_table_function_add_named_parameter(tf, "include", varchar_t);
    duckdb_table_function_add_named_parameter(tf, "crs", varchar_t);
    duckdb_table_function_add_named_parameter(tf, "raster_crs", varchar_t);
    duckdb_table_function_add_named_parameter(tf, "reproject", bool_t);
    duckdb_table_function_add_named_parameter(tf, "nodata", double_t);
    duckdb_table_function_add_named_parameter(tf, "weights", varchar_t);
    duckdb_table_function_add_named_parameter(tf, "invalid", varchar_t);
    duckdb_table_function_add_named_parameter(tf, "threads", bigint_t);

    duckdb_destroy_logical_type(&varchar_t);
    duckdb_destroy_logical_type(&bool_t);
    duckdb_destroy_logical_type(&double_t);
    duckdb_destroy_logical_type(&bigint_t);

    duckdb_table_function_set_bind(tf, zonal_stats_bind);
    duckdb_table_function_set_init(tf, single_thread_cursor_init);
    duckdb_table_function_set_function(tf, zonal_stats_exec);

    duckdb_state st = duckdb_register_table_function(conn, tf);
    duckdb_destroy_table_function(&tf);
    return st == DuckDBSuccess;
}

/* ============================================================================
 * 4 & 5. Vectorized scalar functions on DuckDB GEOMETRY & BLOB (WKB):
 *   - skarve_zonal(geom, raster [, reproject [, crs [, band]]])
 *       -> STRUCT(count DOUBLE, coverage DOUBLE, sum DOUBLE, mean DOUBLE, min DOUBLE, max DOUBLE)
 *   - skarve_zonal_json(geom, raster, stats [, reproject [, crs [, band]]])
 *       -> VARCHAR (JSON object of requested statistics per row)
 * ============================================================================ */

static void scalar_zonal_bind_common(duckdb_bind_info info, bool has_stats_arg) {
    idx_t argc = duckdb_scalar_function_bind_get_argument_count(info);
    duckdb_client_context ctx = NULL;
    duckdb_scalar_function_get_client_context(info, &ctx);

    /* Extract CRS from arg 0 without triggering an implicit cast that strips GEOMETRY('<CRS>'). */
    char *geom_crs = NULL;
    duckdb_expression expr0 = duckdb_scalar_function_bind_get_argument(info, 0);
    if (!expr0) {
        duckdb_scalar_function_bind_set_error(info, "skarve: missing geometry argument");
        if (ctx) duckdb_destroy_client_context(&ctx);
        return;
    }
    duckdb_logical_type lt0 = duckdb_expression_return_type(expr0);
    duckdb_destroy_expression(&expr0);
    if (!lt0) {
        duckdb_scalar_function_bind_set_error(info, "skarve: unable to inspect geometry argument type");
        if (ctx) duckdb_destroy_client_context(&ctx);
        return;
    }
    duckdb_type tid0 = duckdb_get_type_id(lt0);
    if (tid0 == DUCKDB_TYPE_GEOMETRY) {
        geom_crs = duckdb_geometry_type_get_crs(lt0);
    } else if (tid0 != DUCKDB_TYPE_BLOB && tid0 != DUCKDB_TYPE_SQLNULL) {
        duckdb_destroy_logical_type(&lt0);
        if (ctx) duckdb_destroy_client_context(&ctx);
        duckdb_scalar_function_bind_set_error(
            info, "skarve: first argument must be GEOMETRY or BLOB (WKB)");
        return;
    }
    duckdb_destroy_logical_type(&lt0);

    duckdb_value v_raster = NULL;
    duckdb_value v_stats = NULL;
    duckdb_value v_reproject = NULL;
    duckdb_value v_crs = NULL;
    duckdb_value v_band = NULL;

    char *raster = NULL;
    char *stats = NULL;
    char *explicit_crs = NULL;
    bool has_reproject = false;
    bool reproject = false;
    bool has_band = false;
    int64_t band = 1;

    idx_t next_idx = 2;
    if (!fold_scalar_arg(info, ctx, 1, "raster", &v_raster)) {
        goto cleanup;
    }
    if (!v_raster || duckdb_is_null_value(v_raster)) {
        duckdb_scalar_function_bind_set_error(info, "skarve: raster path must not be NULL");
        goto cleanup;
    }
    raster = duckdb_get_varchar(v_raster);

    if (has_stats_arg) {
        if (!fold_scalar_arg(info, ctx, 2, "stats", &v_stats)) {
            goto cleanup;
        }
        if (!v_stats || duckdb_is_null_value(v_stats)) {
            duckdb_scalar_function_bind_set_error(info, "skarve: stats must not be NULL");
            goto cleanup;
        }
        stats = duckdb_get_varchar(v_stats);
        next_idx = 3;
    }

    if (argc > next_idx) {
        if (!fold_scalar_arg(info, ctx, next_idx, "reproject", &v_reproject)) {
            goto cleanup;
        }
        if (v_reproject && !duckdb_is_null_value(v_reproject)) {
            has_reproject = true;
            reproject = duckdb_get_bool(v_reproject);
        }
    }
    if (argc > next_idx + 1) {
        if (!fold_scalar_arg(info, ctx, next_idx + 1, "crs", &v_crs)) {
            goto cleanup;
        }
        if (v_crs && !duckdb_is_null_value(v_crs)) {
            explicit_crs = duckdb_get_varchar(v_crs);
        }
    }
    if (argc > next_idx + 2) {
        if (!fold_scalar_arg(info, ctx, next_idx + 2, "band", &v_band)) {
            goto cleanup;
        }
        if (v_band && !duckdb_is_null_value(v_band)) {
            has_band = true;
            band = duckdb_get_int64(v_band);
        }
    }

    char *err = NULL;
    SkdScalarBind *bind = skd_scalar_bind(
        raster, geom_crs, explicit_crs, has_reproject, reproject, has_band, band, stats, &err);
    if (!bind) {
        duckdb_scalar_function_bind_set_error(info, err ? err : "skarve scalar bind failed");
        skd_free_string(err);
        goto cleanup;
    }

    duckdb_scalar_function_set_bind_data(info, bind, skd_scalar_bind_free);
    duckdb_scalar_function_set_bind_data_copy(info, skd_scalar_bind_copy);

cleanup:
    if (geom_crs) duckdb_free(geom_crs);
    if (raster) duckdb_free(raster);
    if (stats) duckdb_free(stats);
    if (explicit_crs) duckdb_free(explicit_crs);
    if (v_raster) duckdb_destroy_value(&v_raster);
    if (v_stats) duckdb_destroy_value(&v_stats);
    if (v_reproject) duckdb_destroy_value(&v_reproject);
    if (v_crs) duckdb_destroy_value(&v_crs);
    if (v_band) duckdb_destroy_value(&v_band);
    if (ctx) duckdb_destroy_client_context(&ctx);
}

static void scalar_zonal_struct_bind(duckdb_bind_info info) {
    scalar_zonal_bind_common(info, false);
}

static void scalar_zonal_json_bind(duckdb_bind_info info) {
    scalar_zonal_bind_common(info, true);
}

static void scalar_zonal_init(duckdb_init_info info) {
    const SkdScalarBind *bind = (const SkdScalarBind *)duckdb_scalar_function_init_get_bind_data(info);
    if (!bind) {
        duckdb_scalar_function_init_set_error(info, "skarve: missing bind data");
        return;
    }
    char *err = NULL;
    SkdScalarState *state = skd_scalar_init(bind, &err);
    if (!state) {
        duckdb_scalar_function_init_set_error(info, err ? err : "skarve: failed to open raster session");
        skd_free_string(err);
        return;
    }
    duckdb_scalar_function_init_set_state(info, state, skd_scalar_state_free);
}

static bool extract_wkb_chunk(duckdb_data_chunk input, idx_t count,
                              const uint8_t ***ptrs_out, size_t **lens_out) {
    const uint8_t **ptrs = (const uint8_t **)calloc(count ? (size_t)count : 1, sizeof(const uint8_t *));
    size_t *lens = (size_t *)calloc(count ? (size_t)count : 1, sizeof(size_t));
    if (!ptrs || !lens) {
        free(ptrs);
        free(lens);
        return false;
    }
    duckdb_vector geom_vec = duckdb_data_chunk_get_vector(input, 0);
    duckdb_logical_type col_type = duckdb_vector_get_column_type(geom_vec);
    duckdb_type col_tid = col_type ? duckdb_get_type_id(col_type) : DUCKDB_TYPE_INVALID;
    if (col_type) {
        duckdb_destroy_logical_type(&col_type);
    }
    if (col_tid == DUCKDB_TYPE_SQLNULL) {
        *ptrs_out = ptrs;
        *lens_out = lens;
        return true;
    }

    duckdb_string_t *strings = (duckdb_string_t *)duckdb_vector_get_data(geom_vec);
    uint64_t *validity = duckdb_vector_get_validity(geom_vec);

    for (idx_t i = 0; i < count; i++) {
        if (validity && !duckdb_validity_row_is_valid(validity, i)) {
            ptrs[i] = NULL;
            lens[i] = 0;
        } else {
            ptrs[i] = (const uint8_t *)duckdb_string_t_data(&strings[i]);
            lens[i] = (size_t)duckdb_string_t_length(strings[i]);
        }
    }
    *ptrs_out = ptrs;
    *lens_out = lens;
    return true;
}

static void scalar_zonal_struct_exec(duckdb_function_info info, duckdb_data_chunk input,
                                     duckdb_vector output) {
    SkdScalarState *state = (SkdScalarState *)duckdb_scalar_function_get_state(info);
    idx_t count = duckdb_data_chunk_get_size(input);
    if (count == 0) {
        return;
    }
    if (!state) {
        duckdb_scalar_function_set_error(info, "skarve: uninitialized thread state");
        return;
    }

    const uint8_t **ptrs = NULL;
    size_t *lens = NULL;
    if (!extract_wkb_chunk(input, count, &ptrs, &lens)) {
        duckdb_scalar_function_set_error(info, "skarve: out of memory reading WKB chunk");
        return;
    }

    duckdb_vector v_count = duckdb_struct_vector_get_child(output, 0);
    duckdb_vector v_cov = duckdb_struct_vector_get_child(output, 1);
    duckdb_vector v_sum = duckdb_struct_vector_get_child(output, 2);
    duckdb_vector v_mean = duckdb_struct_vector_get_child(output, 3);
    duckdb_vector v_min = duckdb_struct_vector_get_child(output, 4);
    duckdb_vector v_max = duckdb_struct_vector_get_child(output, 5);

    double *d_count = (double *)duckdb_vector_get_data(v_count);
    double *d_cov = (double *)duckdb_vector_get_data(v_cov);
    double *d_sum = (double *)duckdb_vector_get_data(v_sum);
    double *d_mean = (double *)duckdb_vector_get_data(v_mean);
    double *d_min = (double *)duckdb_vector_get_data(v_min);
    double *d_max = (double *)duckdb_vector_get_data(v_max);

    uint8_t *valid_buf = (uint8_t *)calloc((size_t)count * 6, 1);
    if (!valid_buf) {
        free(ptrs);
        free(lens);
        duckdb_scalar_function_set_error(info, "skarve: out of memory allocating validity scratch");
        return;
    }
    uint8_t *m_count = valid_buf + 0 * count;
    uint8_t *m_cov = valid_buf + 1 * count;
    uint8_t *m_sum = valid_buf + 2 * count;
    uint8_t *m_mean = valid_buf + 3 * count;
    uint8_t *m_min = valid_buf + 4 * count;
    uint8_t *m_max = valid_buf + 5 * count;

    char *err = NULL;
    bool ok = skd_scalar_eval_struct(
        state, (size_t)count, ptrs, lens,
        d_count, m_count, d_cov, m_cov, d_sum, m_sum,
        d_mean, m_mean, d_min, m_min, d_max, m_max,
        &err);

    if (!ok) {
        duckdb_scalar_function_set_error(info, err ? err : "skarve_zonal execution failed");
        skd_free_string(err);
        free(valid_buf);
        free(ptrs);
        free(lens);
        return;
    }

    for (idx_t i = 0; i < count; i++) {
        if (!ptrs[i]) {
            set_vector_null(output, i);
            set_vector_null(v_count, i);
            set_vector_null(v_cov, i);
            set_vector_null(v_sum, i);
            set_vector_null(v_mean, i);
            set_vector_null(v_min, i);
            set_vector_null(v_max, i);
        } else {
            if (!m_count[i]) set_vector_null(v_count, i);
            if (!m_cov[i]) set_vector_null(v_cov, i);
            if (!m_sum[i]) set_vector_null(v_sum, i);
            if (!m_mean[i]) set_vector_null(v_mean, i);
            if (!m_min[i]) set_vector_null(v_min, i);
            if (!m_max[i]) set_vector_null(v_max, i);
        }
    }

    free(valid_buf);
    free(ptrs);
    free(lens);
}

static void scalar_zonal_json_exec(duckdb_function_info info, duckdb_data_chunk input,
                                   duckdb_vector output) {
    SkdScalarState *state = (SkdScalarState *)duckdb_scalar_function_get_state(info);
    idx_t count = duckdb_data_chunk_get_size(input);
    if (count == 0) {
        return;
    }
    if (!state) {
        duckdb_scalar_function_set_error(info, "skarve: uninitialized thread state");
        return;
    }

    const uint8_t **ptrs = NULL;
    size_t *lens = NULL;
    if (!extract_wkb_chunk(input, count, &ptrs, &lens)) {
        duckdb_scalar_function_set_error(info, "skarve: out of memory reading WKB chunk");
        return;
    }
    char **out_jsons = (char **)calloc((size_t)count, sizeof(char *));
    if (!out_jsons) {
        free(ptrs);
        free(lens);
        duckdb_scalar_function_set_error(info, "skarve: out of memory allocating JSON outputs");
        return;
    }

    char *err = NULL;
    bool ok = skd_scalar_eval_json(state, (size_t)count, ptrs, lens, out_jsons, &err);
    if (!ok) {
        duckdb_scalar_function_set_error(info, err ? err : "skarve_zonal_json execution failed");
        skd_free_string(err);
        for (idx_t i = 0; i < count; i++) {
            skd_free_string(out_jsons[i]);
        }
        free(out_jsons);
        free(ptrs);
        free(lens);
        return;
    }

    for (idx_t i = 0; i < count; i++) {
        if (!ptrs[i] || !out_jsons[i]) {
            set_vector_null(output, i);
        } else {
            duckdb_vector_assign_string_element_len(
                output, i, out_jsons[i], (idx_t)strlen(out_jsons[i]));
        }
        skd_free_string(out_jsons[i]);
    }

    free(out_jsons);
    free(ptrs);
    free(lens);
}

static duckdb_logical_type make_zonal_struct_type(void) {
    static const char *NAMES[6] = {"count", "coverage", "sum", "mean", "min", "max"};
    duckdb_logical_type member_types[6];
    for (int i = 0; i < 6; i++) {
        member_types[i] = duckdb_create_logical_type(DUCKDB_TYPE_DOUBLE);
    }
    duckdb_logical_type st = duckdb_create_struct_type(member_types, NAMES, 6);
    for (int i = 0; i < 6; i++) {
        duckdb_destroy_logical_type(&member_types[i]);
    }
    return st;
}

static bool register_skarve_zonal_set(duckdb_connection conn) {
    duckdb_scalar_function_set set = duckdb_create_scalar_function_set("skarve_zonal");

    for (int arity = 2; arity <= 5; arity++) {
        duckdb_scalar_function fn = duckdb_create_scalar_function();
        duckdb_scalar_function_set_name(fn, "skarve_zonal");
        duckdb_logical_type t_geom = duckdb_create_logical_type(DUCKDB_TYPE_ANY);
        duckdb_logical_type t_varchar = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
        duckdb_logical_type t_bool = duckdb_create_logical_type(DUCKDB_TYPE_BOOLEAN);
        duckdb_logical_type t_bigint = duckdb_create_logical_type(DUCKDB_TYPE_BIGINT);
        duckdb_logical_type t_ret = make_zonal_struct_type();

        duckdb_scalar_function_add_parameter(fn, t_geom);    /* GEOMETRY('<CRS>') or BLOB */
        duckdb_scalar_function_add_parameter(fn, t_varchar); /* raster */
        if (arity >= 3) duckdb_scalar_function_add_parameter(fn, t_bool);    /* reproject */
        if (arity >= 4) duckdb_scalar_function_add_parameter(fn, t_varchar); /* crs */
        if (arity >= 5) duckdb_scalar_function_add_parameter(fn, t_bigint);  /* band (1-based) */

        duckdb_scalar_function_set_return_type(fn, t_ret);
        duckdb_scalar_function_set_special_handling(fn);
        duckdb_scalar_function_set_bind(fn, scalar_zonal_struct_bind);
        duckdb_scalar_function_set_init(fn, scalar_zonal_init);
        duckdb_scalar_function_set_function(fn, scalar_zonal_struct_exec);

        duckdb_add_scalar_function_to_set(set, fn);

        duckdb_destroy_scalar_function(&fn);
        duckdb_destroy_logical_type(&t_geom);
        duckdb_destroy_logical_type(&t_varchar);
        duckdb_destroy_logical_type(&t_bool);
        duckdb_destroy_logical_type(&t_bigint);
        duckdb_destroy_logical_type(&t_ret);
    }

    duckdb_state st = duckdb_register_scalar_function_set(conn, set);
    duckdb_destroy_scalar_function_set(&set);
    return st == DuckDBSuccess;
}

static bool register_skarve_zonal_json_set(duckdb_connection conn) {
    duckdb_scalar_function_set set = duckdb_create_scalar_function_set("skarve_zonal_json");

    for (int arity = 3; arity <= 6; arity++) {
        duckdb_scalar_function fn = duckdb_create_scalar_function();
        duckdb_scalar_function_set_name(fn, "skarve_zonal_json");
        duckdb_logical_type t_geom = duckdb_create_logical_type(DUCKDB_TYPE_ANY);
        duckdb_logical_type t_varchar = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
        duckdb_logical_type t_bool = duckdb_create_logical_type(DUCKDB_TYPE_BOOLEAN);
        duckdb_logical_type t_bigint = duckdb_create_logical_type(DUCKDB_TYPE_BIGINT);

        duckdb_scalar_function_add_parameter(fn, t_geom);    /* GEOMETRY('<CRS>') or BLOB */
        duckdb_scalar_function_add_parameter(fn, t_varchar); /* raster */
        duckdb_scalar_function_add_parameter(fn, t_varchar); /* stats */
        if (arity >= 4) duckdb_scalar_function_add_parameter(fn, t_bool);    /* reproject */
        if (arity >= 5) duckdb_scalar_function_add_parameter(fn, t_varchar); /* crs */
        if (arity >= 6) duckdb_scalar_function_add_parameter(fn, t_bigint);  /* band (1-based) */

        duckdb_scalar_function_set_return_type(fn, t_varchar);
        duckdb_scalar_function_set_special_handling(fn);
        duckdb_scalar_function_set_bind(fn, scalar_zonal_json_bind);
        duckdb_scalar_function_set_init(fn, scalar_zonal_init);
        duckdb_scalar_function_set_function(fn, scalar_zonal_json_exec);

        duckdb_add_scalar_function_to_set(set, fn);

        duckdb_destroy_scalar_function(&fn);
        duckdb_destroy_logical_type(&t_geom);
        duckdb_destroy_logical_type(&t_varchar);
        duckdb_destroy_logical_type(&t_bool);
        duckdb_destroy_logical_type(&t_bigint);
    }

    duckdb_state st = duckdb_register_scalar_function_set(conn, set);
    duckdb_destroy_scalar_function_set(&set);
    return st == DuckDBSuccess;
}

/* ============================================================================
 * Extension entrypoint (invoked by exported Rust `skarve_init_c_api`)
 * ============================================================================ */

static void *g_bound_duckdb_open = NULL;

bool skarve_duckdb_init_c_api(duckdb_extension_info info, struct duckdb_extension_access *access) {
    if (!info || !access || !access->get_api || !access->get_database) {
        return false;
    }
    duckdb_ext_api_v1 *res =
        (duckdb_ext_api_v1 *)access->get_api(info, DUCKDB_EXTENSION_API_VERSION_STRING);
    if (!res) {
        return false;
    }
    /* Guard against loading one shared library image into two distinct DuckDB engines in one process. */
    void *engine_id = NULL;
    memcpy(&engine_id, res, sizeof(void *));
    if (g_bound_duckdb_open != NULL && g_bound_duckdb_open != engine_id) {
        access->set_error(
            info,
            "skarve: cannot load extension into two distinct DuckDB library images in the same process");
        return false;
    }
    g_bound_duckdb_open = engine_id;
    duckdb_ext_api = *res;

    duckdb_database *db = access->get_database(info);
    if (!db) {
        access->set_error(info, "skarve: DuckDB database handle is null");
        return false;
    }

    duckdb_connection conn = NULL;
    if (duckdb_connect(*db, &conn) == DuckDBError) {
        access->set_error(info, "skarve: failed to open registration connection");
        return false;
    }

    const char *failed = NULL;
    if (!register_skarve_version(conn)) failed = "skarve_version";
    else if (!register_skarve_raster_info(conn)) failed = "skarve_raster_info";
    else if (!register_skarve_zonal_stats(conn)) failed = "skarve_zonal_stats";
    else if (!register_skarve_zonal_json_set(conn)) failed = "skarve_zonal_json";
    else if (!register_skarve_zonal_set(conn)) failed = "skarve_zonal";

    duckdb_disconnect(&conn);
    if (failed) {
        char msg[128];
        snprintf(msg, sizeof(msg), "skarve: failed to register SQL function '%s'", failed);
        access->set_error(info, msg);
        return false;
    }
    return true;
}
