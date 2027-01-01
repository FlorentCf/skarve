/*
 * Thin C11 bridge between DuckDB's stable C Extension API (v1.5.6, compatible with
 * DuckDB 1.5.6 and 2.0.x) and the Rust Skarve extension core.
 *
 * Registers 6 DuckDB `SET skarve_*` configuration options, 12 table functions
 * (fixed-schema & side-effecting functions execute lazily in `init()` so `bind()`
 * / `DESCRIBE` / `EXPLAIN` / `con.sql()` never cause duplicate side effects),
 * and 16 vectorized scalar functions / function sets.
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

typedef struct SkdTable SkdTable;
typedef struct SkdScalarBind SkdScalarBind;
typedef struct SkdScalarState SkdScalarState;
typedef struct SkdSampleBind SkdSampleBind;
typedef struct SkdSampleState SkdSampleState;

enum {
    SKD_COL_BIGINT = 0,
    SKD_COL_DOUBLE = 1,
    SKD_COL_BOOLEAN = 2,
    SKD_COL_VARCHAR = 3,
    SKD_COL_BLOB = 4,
    SKD_COL_GEOMETRY = 5
};

typedef struct {
    const char *zones;
    const char *raster;
    const char *stats;
    const char *bands;
    const char *include;
    const char *layer;
    const char *crs;
    const char *raster_crs;
    bool has_reproject;
    bool reproject;
    bool has_nodata;
    double nodata;
    const char *weights;
    const char *invalid;
    bool has_threads;
    int64_t threads;
    const char *names;
    bool has_geometries;
    bool geometries;
} SkdZonalStatsParams;

typedef struct {
    const char *zones;
    const char *raster;
    const char *output_plan;
    const char *include;
    const char *layer;
    const char *crs;
    bool has_reproject;
    bool reproject;
    const char *invalid;
    bool has_threads;
    int64_t threads;
} SkdPrepareZonesParams;

typedef struct {
    const char *plan_path;
    const char *raster;
    const char *stats;
    const char *bands;
    const char *weights;
    bool has_nodata;
    double nodata;
    const char *raster_crs;
    const char *names;
    bool has_threads;
    int64_t threads;
    bool has_max_bytes;
    int64_t max_bytes;
} SkdApplyPlanParams;

typedef struct {
    const char *source;
    const char *geometry_column;
    const char *columns;
    bool has_include_geometry;
    bool include_geometry;
    const char *bbox;
    const char *polygon;
    const char *crs;
    const char *filter_crs;
    bool has_reproject_filter;
    bool reproject_filter;
    const char *output;
    bool has_limit;
    int64_t limit;
    bool has_prune_row_groups;
    bool prune_row_groups;
    bool has_prune_pages;
    bool prune_pages;
} SkdQueryGeoParquetParams;

/* ---------- Rust FFI exports ---------- */

extern void skd_free_string(char *ptr);
extern const char *skd_version_str(void);
extern int64_t skd_cache_clear(void);
extern bool skd_crs_equal(const char *a, const char *b, bool *out_equal, char **err_out);
extern char *skd_crs_normalize(const char *crs, char **err_out);

/* Unified SkdTable accessors */
extern void skd_table_free(SkdTable *table);
extern size_t skd_table_rows(const SkdTable *table);
extern size_t skd_table_cols(const SkdTable *table);
extern const char *skd_table_col_name(const SkdTable *table, size_t col);
extern uint32_t skd_table_col_kind(const SkdTable *table, size_t col);
extern bool skd_table_cell_i64(const SkdTable *table, size_t row, size_t col, int64_t *val_out);
extern bool skd_table_cell_f64(const SkdTable *table, size_t row, size_t col, double *val_out);
extern bool skd_table_cell_bool(const SkdTable *table, size_t row, size_t col, bool *val_out);
extern bool skd_table_cell_bytes(const SkdTable *table, size_t row, size_t col,
                                 const uint8_t **ptr_out, size_t *len_out);

/* Table function builders */
extern SkdTable *skd_raster_info_bind(const char *raster, const char *header_cache_dir,
                                      bool allow_http, char **err_out);
extern SkdTable *skd_stats_list_bind(char **err_out);
extern SkdTable *skd_cache_info_bind(char **err_out);
extern SkdTable *skd_read_pixels_bind(const char *raster, bool has_band, int64_t band,
                                      bool has_bbox, double min_x, double min_y, double max_x, double max_y,
                                      bool skip_nodata, bool has_max_pixels, int64_t max_pixels,
                                      const char *header_cache_dir, bool allow_http, char **err_out);
extern SkdTable *skd_compile_skv_bind(const char *source, const char *output,
                                      bool has_chunk_edge, int64_t chunk_edge,
                                      bool has_band_group, int64_t band_group,
                                      const char *payload_layout, const char *codec, const char *predictor,
                                      bool has_level, int64_t level,
                                      bool has_summaries, bool summaries,
                                      bool allow_http, char **err_out);
extern SkdTable *skd_verify_skv_bind(const char *path, char **err_out);
extern SkdTable *skd_export_header_bind(const char *source, const char *output,
                                        bool include_directory, bool allow_http, char **err_out);
extern SkdTable *skd_zonal_stats_bind(const SkdZonalStatsParams *params, bool default_reproject,
                                      const char *default_invalid, int64_t default_threads,
                                      const char *header_cache_dir, bool allow_http, char **err_out);
extern SkdTable *skd_prepare_zones_bind(const SkdPrepareZonesParams *params, bool default_reproject,
                                        const char *default_invalid, int64_t default_threads,
                                        const char *header_cache_dir, bool allow_http, char **err_out);
extern SkdTable *skd_apply_plan_bind(const SkdApplyPlanParams *params, int64_t default_threads,
                                     const char *header_cache_dir, bool allow_http, char **err_out);
extern SkdTable *skd_geoparquet_info_bind(const char *source, char **err_out);
extern SkdTable *skd_query_geoparquet_bind(const SkdQueryGeoParquetParams *params, char **err_out);

/* Scalar zonal functions */
extern SkdScalarBind *skd_scalar_bind(const char *raster, const char *geom_crs, const char *explicit_crs,
                                      bool has_reproject, bool reproject, bool default_reproject,
                                      const char *default_invalid, const char *bands_csv,
                                      bool has_band, int64_t band, const char *stats_csv,
                                      bool cache_readers, const char *header_cache_dir,
                                      bool allow_http, char **err_out);
extern void *skd_scalar_bind_copy(void *data);
extern void skd_scalar_bind_free(void *data);
extern SkdScalarState *skd_scalar_init(const SkdScalarBind *bind, char **err_out);
extern void skd_scalar_state_free(void *state);
extern size_t skd_scalar_stat_count(const SkdScalarState *state);
extern const char *skd_scalar_stat_name(const SkdScalarState *state, size_t idx);
extern size_t skd_scalar_band_count(const SkdScalarState *state);
extern int64_t skd_scalar_band_id(const SkdScalarState *state, size_t idx);

extern bool skd_scalar_eval_struct(SkdScalarState *state, size_t count,
                                   const uint8_t *const *wkb_ptrs, const size_t *wkb_lens,
                                   double *out_count, uint8_t *valid_count,
                                   double *out_coverage, uint8_t *valid_coverage,
                                   double *out_sum, uint8_t *valid_sum,
                                   double *out_mean, uint8_t *valid_mean,
                                   double *out_min, uint8_t *valid_min,
                                   double *out_max, uint8_t *valid_max,
                                   char **err_out);
extern bool skd_scalar_eval_single(SkdScalarState *state, size_t count,
                                   const uint8_t *const *wkb_ptrs, const size_t *wkb_lens,
                                   double *out_vals, uint8_t *out_valid, char **err_out);
extern bool skd_scalar_eval_matrix(SkdScalarState *state, size_t count,
                                   const uint8_t *const *wkb_ptrs, const size_t *wkb_lens,
                                   size_t expected_cols, double *out_vals, uint8_t *out_valid,
                                   char **err_out);
extern bool skd_scalar_eval_json(SkdScalarState *state, size_t count,
                                 const uint8_t *const *wkb_ptrs, const size_t *wkb_lens,
                                 char **out_jsons, char **err_out);

/* Scalar point sampling functions */
extern SkdSampleBind *skd_sample_bind(const char *raster, const char *geom_crs, const char *explicit_crs,
                                      bool has_reproject, bool reproject, bool default_reproject,
                                      const char *bands_csv, bool has_band, int64_t band,
                                      bool cache_readers, const char *header_cache_dir,
                                      bool allow_http, char **err_out);
extern void *skd_sample_bind_copy(void *data);
extern void skd_sample_bind_free(void *data);
extern SkdSampleState *skd_sample_init(const SkdSampleBind *bind, char **err_out);
extern void skd_sample_state_free(void *state);
extern size_t skd_sample_band_count(const SkdSampleState *state);
extern int64_t skd_sample_band_id(const SkdSampleState *state, size_t idx);
extern bool skd_sample_eval(SkdSampleState *state, size_t count,
                            const uint8_t *const *wkb_ptrs, const size_t *wkb_lens,
                            double *out_vals, uint8_t *out_valid, char **err_out);

/* ---------- Session configuration helpers ---------- */

typedef struct {
    int64_t threads;
    bool reproject;
    bool cache_readers;
    bool allow_http;
    char *invalid;
    char *header_cache_dir;
} SkdSettings;

static void read_settings(duckdb_client_context ctx, SkdSettings *out) {
    out->threads = 0;
    out->reproject = false;
    out->cache_readers = true;
    out->allow_http = false;
    out->invalid = NULL;
    out->header_cache_dir = NULL;
    if (!ctx) return;

    duckdb_config_option_scope scope = DUCKDB_CONFIG_OPTION_SCOPE_INVALID;
    duckdb_value v = duckdb_client_context_get_config_option(ctx, "skarve_threads", &scope);
    if (v) {
        if (!duckdb_is_null_value(v)) out->threads = duckdb_get_int64(v);
        duckdb_destroy_value(&v);
    }
    v = duckdb_client_context_get_config_option(ctx, "skarve_reproject", &scope);
    if (v) {
        if (!duckdb_is_null_value(v)) out->reproject = duckdb_get_bool(v);
        duckdb_destroy_value(&v);
    }
    v = duckdb_client_context_get_config_option(ctx, "skarve_cache_readers", &scope);
    if (v) {
        if (!duckdb_is_null_value(v)) out->cache_readers = duckdb_get_bool(v);
        duckdb_destroy_value(&v);
    }
    v = duckdb_client_context_get_config_option(ctx, "skarve_allow_http", &scope);
    if (v) {
        if (!duckdb_is_null_value(v)) out->allow_http = duckdb_get_bool(v);
        duckdb_destroy_value(&v);
    }
    v = duckdb_client_context_get_config_option(ctx, "skarve_invalid", &scope);
    if (v) {
        if (!duckdb_is_null_value(v)) out->invalid = duckdb_get_varchar(v);
        duckdb_destroy_value(&v);
    }
    v = duckdb_client_context_get_config_option(ctx, "skarve_header_cache_dir", &scope);
    if (v) {
        if (!duckdb_is_null_value(v)) out->header_cache_dir = duckdb_get_varchar(v);
        duckdb_destroy_value(&v);
    }
}

static void free_settings(SkdSettings *s) {
    if (s->invalid) duckdb_free(s->invalid);
    if (s->header_cache_dir) duckdb_free(s->header_cache_dir);
    s->invalid = NULL;
    s->header_cache_dir = NULL;
}

static bool register_bool_opt(duckdb_connection conn, const char *name, bool def_val, const char *desc) {
    duckdb_config_option opt = duckdb_create_config_option();
    duckdb_logical_type t = duckdb_create_logical_type(DUCKDB_TYPE_BOOLEAN);
    duckdb_value def = duckdb_create_bool(def_val);
    duckdb_config_option_set_name(opt, name);
    duckdb_config_option_set_type(opt, t);
    duckdb_config_option_set_default_value(opt, def);
    duckdb_config_option_set_default_scope(opt, DUCKDB_CONFIG_OPTION_SCOPE_SESSION);
    duckdb_config_option_set_description(opt, desc);
    duckdb_state st = duckdb_register_config_option(conn, opt);
    duckdb_destroy_value(&def);
    duckdb_destroy_logical_type(&t);
    duckdb_destroy_config_option(&opt);
    return st == DuckDBSuccess;
}

static bool register_varchar_opt(duckdb_connection conn, const char *name, const char *def_val, const char *desc) {
    duckdb_config_option opt = duckdb_create_config_option();
    duckdb_logical_type t = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
    duckdb_value def = duckdb_create_varchar(def_val);
    duckdb_config_option_set_name(opt, name);
    duckdb_config_option_set_type(opt, t);
    duckdb_config_option_set_default_value(opt, def);
    duckdb_config_option_set_default_scope(opt, DUCKDB_CONFIG_OPTION_SCOPE_SESSION);
    duckdb_config_option_set_description(opt, desc);
    duckdb_state st = duckdb_register_config_option(conn, opt);
    duckdb_destroy_value(&def);
    duckdb_destroy_logical_type(&t);
    duckdb_destroy_config_option(&opt);
    return st == DuckDBSuccess;
}

static bool register_config_options(duckdb_connection conn) {
    /* 1. skarve_threads */
    {
        duckdb_config_option opt = duckdb_create_config_option();
        duckdb_logical_type t = duckdb_create_logical_type(DUCKDB_TYPE_BIGINT);
        duckdb_value def = duckdb_create_int64(0);
        duckdb_config_option_set_name(opt, "skarve_threads");
        duckdb_config_option_set_type(opt, t);
        duckdb_config_option_set_default_value(opt, def);
        duckdb_config_option_set_default_scope(opt, DUCKDB_CONFIG_OPTION_SCOPE_SESSION);
        duckdb_config_option_set_description(
            opt, "Default thread count for Skarve table functions (0 = automatic all cores)");
        duckdb_state st = duckdb_register_config_option(conn, opt);
        duckdb_destroy_value(&def);
        duckdb_destroy_logical_type(&t);
        duckdb_destroy_config_option(&opt);
        if (st == DuckDBError) return false;
    }
    if (!register_bool_opt(conn, "skarve_reproject", false,
                           "Allow explicit session-level CRS reprojection for Skarve queries (default false)"))
        return false;
    if (!register_varchar_opt(conn, "skarve_invalid", "error",
                              "Policy for invalid/self-intersecting zone polygons: 'error', 'null', or 'repair'"))
        return false;
    if (!register_bool_opt(conn, "skarve_cache_readers", true,
                           "Pool verified open Skarve readers and TileCaches across SQL queries (default true)"))
        return false;
    if (!register_varchar_opt(conn, "skarve_header_cache_dir", "",
                              "Optional directory containing SKHD v1 header snapshots for zero-RTT remote COG/SKV opens"))
        return false;
    if (!register_bool_opt(conn, "skarve_allow_http", false,
                           "Allow plain unencrypted http:// raster URLs (default false; https:// and buckets always allowed)"))
        return false;
    return true;
}

/* ---------- Generic vector, parameter & table emission helpers ---------- */

static void set_vector_null(duckdb_vector vec, idx_t row) {
    duckdb_vector_ensure_validity_writable(vec);
    uint64_t *validity = duckdb_vector_get_validity(vec);
    duckdb_validity_set_row_invalid(validity, row);
}

static char *dup_named_varchar(duckdb_bind_info info, const char *name) {
    duckdb_value val = duckdb_bind_get_named_parameter(info, name);
    if (!val) return NULL;
    char *res = NULL;
    if (!duckdb_is_null_value(val)) res = duckdb_get_varchar(val);
    duckdb_destroy_value(&val);
    return res;
}

static bool get_named_bool(duckdb_bind_info info, const char *name, bool *out) {
    duckdb_value val = duckdb_bind_get_named_parameter(info, name);
    if (!val) return false;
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
    if (!val) return false;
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
    if (!val) return false;
    bool present = false;
    if (!duckdb_is_null_value(val)) {
        *out = duckdb_get_int64(val);
        present = true;
    }
    duckdb_destroy_value(&val);
    return present;
}

static char *dup_pos_varchar(duckdb_bind_info info, idx_t idx, const char *fn_name, const char *arg_name) {
    duckdb_value val = duckdb_bind_get_parameter(info, idx);
    if (!val || duckdb_is_null_value(val)) {
        if (val) duckdb_destroy_value(&val);
        char msg[192];
        snprintf(msg, sizeof(msg), "%s: '%s' must not be NULL", fn_name, arg_name);
        duckdb_bind_set_error(info, msg);
        return NULL;
    }
    char *s = duckdb_get_varchar(val);
    duckdb_destroy_value(&val);
    return s;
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
        if (duckdb_error_data_has_error(err)) {
            const char *m = duckdb_error_data_message(err);
            duckdb_scalar_function_bind_set_error(info, m ? m : "failed to fold argument");
            duckdb_destroy_error_data(&err);
            if (folded) duckdb_destroy_value(&folded);
            return false;
        }
        duckdb_destroy_error_data(&err);
    }
    *out_val = folded;
    return true;
}

static void add_fixed_columns(duckdb_bind_info info, const char *const *names,
                              const duckdb_type *types, size_t n) {
    for (size_t c = 0; c < n; c++) {
        duckdb_logical_type lt = duckdb_create_logical_type(types[c]);
        duckdb_bind_add_result_column(info, names[c], lt);
        duckdb_destroy_logical_type(&lt);
    }
}

static void emit_table_chunk(const SkdTable *table, size_t *offset_ptr, duckdb_data_chunk output) {
    if (!table) {
        duckdb_data_chunk_set_size(output, 0);
        return;
    }
    size_t total = skd_table_rows(table);
    if (*offset_ptr >= total) {
        duckdb_data_chunk_set_size(output, 0);
        return;
    }
    size_t cap = (size_t)duckdb_vector_size();
    size_t n = total - *offset_ptr;
    if (n > cap) n = cap;

    size_t ncols = skd_table_cols(table);
    for (size_t c = 0; c < ncols; c++) {
        duckdb_vector vec = duckdb_data_chunk_get_vector(output, (idx_t)c);
        uint32_t kind = skd_table_col_kind(table, c);
        if (kind == SKD_COL_BIGINT) {
            int64_t *dst = (int64_t *)duckdb_vector_get_data(vec);
            for (size_t i = 0; i < n; i++) {
                int64_t v = 0;
                if (skd_table_cell_i64(table, *offset_ptr + i, c, &v)) dst[i] = v;
                else set_vector_null(vec, (idx_t)i);
            }
        } else if (kind == SKD_COL_DOUBLE) {
            double *dst = (double *)duckdb_vector_get_data(vec);
            for (size_t i = 0; i < n; i++) {
                double v = 0.0;
                if (skd_table_cell_f64(table, *offset_ptr + i, c, &v)) dst[i] = v;
                else set_vector_null(vec, (idx_t)i);
            }
        } else if (kind == SKD_COL_BOOLEAN) {
            bool *dst = (bool *)duckdb_vector_get_data(vec);
            for (size_t i = 0; i < n; i++) {
                bool v = false;
                if (skd_table_cell_bool(table, *offset_ptr + i, c, &v)) dst[i] = v;
                else set_vector_null(vec, (idx_t)i);
            }
        } else if (kind == SKD_COL_BLOB || kind == SKD_COL_GEOMETRY) {
            for (size_t i = 0; i < n; i++) {
                const uint8_t *ptr = NULL;
                size_t len = 0;
                if (skd_table_cell_bytes(table, *offset_ptr + i, c, &ptr, &len)) {
                    duckdb_unsafe_vector_assign_string_element_len(
                        vec, (idx_t)i, (const char *)ptr, (idx_t)len);
                } else {
                    set_vector_null(vec, (idx_t)i);
                }
            }
        } else {
            for (size_t i = 0; i < n; i++) {
                const uint8_t *ptr = NULL;
                size_t len = 0;
                if (skd_table_cell_bytes(table, *offset_ptr + i, c, &ptr, &len)) {
                    duckdb_vector_assign_string_element_len(
                        vec, (idx_t)i, (const char *)ptr, (idx_t)len);
                } else {
                    set_vector_null(vec, (idx_t)i);
                }
            }
        }
    }

    *offset_ptr += n;
    duckdb_data_chunk_set_size(output, (idx_t)n);
}

/* ---------- Eager-schema table cursor (for dynamic-schema functions) ---------- */

typedef struct {
    SkdTable *eager_table; /* non-NULL for dynamic-schema bind */
    SkdTable *(*lazy_run)(void *args, char **err_out);
    void *lazy_args;
    void (*lazy_free)(void *args);
} TableBindData;

typedef struct {
    SkdTable *owned_table; /* non-NULL if produced lazily in init() */
    const SkdTable *table; /* points to owned_table or bind->eager_table */
    size_t offset;
} TableScanState;

static void destroy_table_bind_data(void *ptr) {
    TableBindData *b = (TableBindData *)ptr;
    if (!b) return;
    if (b->eager_table) skd_table_free(b->eager_table);
    if (b->lazy_args && b->lazy_free) b->lazy_free(b->lazy_args);
    free(b);
}

static void destroy_table_scan_state(void *ptr) {
    TableScanState *s = (TableScanState *)ptr;
    if (!s) return;
    if (s->owned_table) skd_table_free(s->owned_table);
    free(s);
}

static void finish_bind_eager_table(duckdb_bind_info info, SkdTable *table, char *err, const char *fn_name) {
    if (!table) {
        duckdb_bind_set_error(info, err ? err : fn_name);
        skd_free_string(err);
        return;
    }
    skd_free_string(err);

    size_t ncols = skd_table_cols(table);
    for (size_t c = 0; c < ncols; c++) {
        const char *name = skd_table_col_name(table, c);
        uint32_t kind = skd_table_col_kind(table, c);
        duckdb_type dt = DUCKDB_TYPE_VARCHAR;
        if (kind == SKD_COL_BIGINT) dt = DUCKDB_TYPE_BIGINT;
        else if (kind == SKD_COL_DOUBLE) dt = DUCKDB_TYPE_DOUBLE;
        else if (kind == SKD_COL_BOOLEAN) dt = DUCKDB_TYPE_BOOLEAN;
        else if (kind == SKD_COL_BLOB) dt = DUCKDB_TYPE_BLOB;
        else if (kind == SKD_COL_GEOMETRY) dt = DUCKDB_TYPE_GEOMETRY;

        duckdb_logical_type lt = duckdb_create_logical_type(dt);
        duckdb_bind_add_result_column(info, name ? name : "col", lt);
        duckdb_destroy_logical_type(&lt);
    }

    TableBindData *bd = (TableBindData *)calloc(1, sizeof(TableBindData));
    if (!bd) {
        skd_table_free(table);
        duckdb_bind_set_error(info, "out of memory allocating bind data");
        return;
    }
    bd->eager_table = table;
    duckdb_bind_set_cardinality(info, (idx_t)skd_table_rows(table), true);
    duckdb_bind_set_bind_data(info, bd, destroy_table_bind_data);
}

static void finish_bind_lazy_table(duckdb_bind_info info,
                                   SkdTable *(*run_fn)(void *, char **),
                                   void *args,
                                   void (*free_fn)(void *)) {
    TableBindData *bd = (TableBindData *)calloc(1, sizeof(TableBindData));
    if (!bd) {
        if (args && free_fn) free_fn(args);
        duckdb_bind_set_error(info, "out of memory allocating lazy bind data");
        return;
    }
    bd->lazy_run = run_fn;
    bd->lazy_args = args;
    bd->lazy_free = free_fn;
    duckdb_bind_set_bind_data(info, bd, destroy_table_bind_data);
}

static void unified_table_init(duckdb_init_info info) {
    TableBindData *bd = (TableBindData *)duckdb_init_get_bind_data(info);
    TableScanState *state = (TableScanState *)calloc(1, sizeof(TableScanState));
    if (!state) {
        duckdb_init_set_error(info, "out of memory allocating scan state");
        return;
    }
    if (bd->lazy_run) {
        char *err = NULL;
        SkdTable *tbl = bd->lazy_run(bd->lazy_args, &err);
        if (!tbl) {
            duckdb_init_set_error(info, err ? err : "skarve table function failed");
            skd_free_string(err);
            free(state);
            return;
        }
        skd_free_string(err);
        state->owned_table = tbl;
        state->table = tbl;
    } else {
        state->table = bd->eager_table;
    }
    duckdb_init_set_max_threads(info, 1);
    duckdb_init_set_init_data(info, state, destroy_table_scan_state);
}

static void unified_table_exec(duckdb_function_info info, duckdb_data_chunk output) {
    TableScanState *state = (TableScanState *)duckdb_function_get_init_data(info);
    emit_table_chunk(state->table, &state->offset, output);
}

/* ============================================================================
 * 1. Simple utility scalar functions
 * ============================================================================ */

static void skarve_version_exec(duckdb_function_info info, duckdb_data_chunk input, duckdb_vector output) {
    (void)info;
    idx_t count = duckdb_data_chunk_get_size(input);
    const char *ver = skd_version_str();
    size_t ver_len = strlen(ver);
    for (idx_t i = 0; i < count; i++) {
        duckdb_vector_assign_string_element_len(output, i, ver, (idx_t)ver_len);
    }
}

static void skarve_cache_clear_exec(duckdb_function_info info, duckdb_data_chunk input, duckdb_vector output) {
    (void)info;
    idx_t count = duckdb_data_chunk_get_size(input);
    int64_t *dst = (int64_t *)duckdb_vector_get_data(output);
    for (idx_t i = 0; i < count; i++) {
        dst[i] = skd_cache_clear();
    }
}

static void skarve_crs_equal_exec(duckdb_function_info info, duckdb_data_chunk input, duckdb_vector output) {
    idx_t count = duckdb_data_chunk_get_size(input);
    duckdb_vector va = duckdb_data_chunk_get_vector(input, 0);
    duckdb_vector vb = duckdb_data_chunk_get_vector(input, 1);
    duckdb_string_t *sa = (duckdb_string_t *)duckdb_vector_get_data(va);
    duckdb_string_t *sb = (duckdb_string_t *)duckdb_vector_get_data(vb);
    uint64_t *val_a = duckdb_vector_get_validity(va);
    uint64_t *val_b = duckdb_vector_get_validity(vb);
    bool *dst = (bool *)duckdb_vector_get_data(output);

    for (idx_t i = 0; i < count; i++) {
        if ((val_a && !duckdb_validity_row_is_valid(val_a, i)) ||
            (val_b && !duckdb_validity_row_is_valid(val_b, i))) {
            set_vector_null(output, i);
            continue;
        }
        size_t la = (size_t)duckdb_string_t_length(sa[i]);
        size_t lb = (size_t)duckdb_string_t_length(sb[i]);
        char *ba = (char *)malloc(la + 1);
        char *bb = (char *)malloc(lb + 1);
        if (!ba || !bb) {
            free(ba);
            free(bb);
            duckdb_scalar_function_set_error(info, "skarve_crs_equal: out of memory");
            return;
        }
        memcpy(ba, duckdb_string_t_data(&sa[i]), la);
        ba[la] = '\0';
        memcpy(bb, duckdb_string_t_data(&sb[i]), lb);
        bb[lb] = '\0';

        bool eq = false;
        char *err = NULL;
        bool ok = skd_crs_equal(ba, bb, &eq, &err);
        free(ba);
        free(bb);
        if (!ok) {
            duckdb_scalar_function_set_error(info, err ? err : "skarve_crs_equal failed");
            skd_free_string(err);
            return;
        }
        dst[i] = eq;
    }
}

static void skarve_crs_normalize_exec(duckdb_function_info info, duckdb_data_chunk input, duckdb_vector output) {
    idx_t count = duckdb_data_chunk_get_size(input);
    duckdb_vector va = duckdb_data_chunk_get_vector(input, 0);
    duckdb_string_t *sa = (duckdb_string_t *)duckdb_vector_get_data(va);
    uint64_t *val_a = duckdb_vector_get_validity(va);

    for (idx_t i = 0; i < count; i++) {
        if (val_a && !duckdb_validity_row_is_valid(val_a, i)) {
            set_vector_null(output, i);
            continue;
        }
        size_t la = (size_t)duckdb_string_t_length(sa[i]);
        char *ba = (char *)malloc(la + 1);
        if (!ba) {
            duckdb_scalar_function_set_error(info, "skarve_crs_normalize: out of memory");
            return;
        }
        memcpy(ba, duckdb_string_t_data(&sa[i]), la);
        ba[la] = '\0';

        char *err = NULL;
        char *norm = skd_crs_normalize(ba, &err);
        free(ba);
        if (!norm) {
            duckdb_scalar_function_set_error(info, err ? err : "skarve_crs_normalize failed");
            skd_free_string(err);
            return;
        }
        duckdb_vector_assign_string_element_len(output, i, norm, (idx_t)strlen(norm));
        skd_free_string(norm);
    }
}

/* ============================================================================
 * 2. Table functions: Lazy fixed-schema builders + Dynamic-schema builders
 * ============================================================================ */

/* --- 2.1 skarve_raster_info (lazy) --- */
typedef struct {
    char *raster;
    char *header_cache_dir;
    bool allow_http;
} RasterInfoArgs;

static void free_raster_info_args(void *p) {
    RasterInfoArgs *a = (RasterInfoArgs *)p;
    if (!a) return;
    if (a->raster) duckdb_free(a->raster);
    if (a->header_cache_dir) duckdb_free(a->header_cache_dir);
    free(a);
}

static SkdTable *run_raster_info_lazy(void *p, char **err) {
    RasterInfoArgs *a = (RasterInfoArgs *)p;
    return skd_raster_info_bind(a->raster, a->header_cache_dir, a->allow_http, err);
}

static void raster_info_bind(duckdb_bind_info info) {
    char *raster = dup_pos_varchar(info, 0, "skarve_raster_info", "raster");
    if (!raster) return;
    duckdb_client_context ctx = NULL;
    duckdb_table_function_get_client_context(info, &ctx);
    SkdSettings cfg;
    read_settings(ctx, &cfg);
    if (ctx) duckdb_destroy_client_context(&ctx);

    RasterInfoArgs *args = (RasterInfoArgs *)calloc(1, sizeof(RasterInfoArgs));
    if (!args) {
        duckdb_free(raster);
        free_settings(&cfg);
        duckdb_bind_set_error(info, "out of memory");
        return;
    }
    args->raster = raster;
    args->header_cache_dir = cfg.header_cache_dir;
    cfg.header_cache_dir = NULL;
    args->allow_http = cfg.allow_http;
    free_settings(&cfg);

    static const char *NAMES[19] = {
        "location", "format", "width", "height", "band_count", "crs",
        "pixel_width", "pixel_height", "min_x", "min_y", "max_x", "max_y",
        "band", "scalar_type", "nodata", "scale", "offset", "unit", "description"
    };
    static const duckdb_type TYPES[19] = {
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT,
        DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE,
        DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE,
        DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE,
        DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR
    };
    add_fixed_columns(info, NAMES, TYPES, 19);
    finish_bind_lazy_table(info, run_raster_info_lazy, args, free_raster_info_args);
}

/* --- 2.2 skarve_stats_list (lazy) --- */
static SkdTable *run_stats_list_lazy(void *p, char **err) {
    (void)p;
    return skd_stats_list_bind(err);
}

static void stats_list_bind(duckdb_bind_info info) {
    static const char *NAMES[3] = {"name", "category", "description"};
    static const duckdb_type TYPES[3] = {DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR};
    add_fixed_columns(info, NAMES, TYPES, 3);
    finish_bind_lazy_table(info, run_stats_list_lazy, NULL, NULL);
}

/* --- 2.3 skarve_cache_info (lazy, always live at exec time!) --- */
static SkdTable *run_cache_info_lazy(void *p, char **err) {
    (void)p;
    return skd_cache_info_bind(err);
}

static void cache_info_bind(duckdb_bind_info info) {
    static const char *NAMES[5] = {"raster", "kind", "cached_handles", "hits", "misses"};
    static const duckdb_type TYPES[5] = {
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT
    };
    add_fixed_columns(info, NAMES, TYPES, 5);
    finish_bind_lazy_table(info, run_cache_info_lazy, NULL, NULL);
}

/* --- 2.4 skarve_read_pixels (lazy) --- */
typedef struct {
    char *raster;
    char *header_cache_dir;
    bool allow_http;
    bool has_band;
    int64_t band;
    bool has_bbox;
    double min_x, min_y, max_x, max_y;
    bool skip_nodata;
    bool has_max_pixels;
    int64_t max_pixels;
} ReadPixelsArgs;

static void free_read_pixels_args(void *p) {
    ReadPixelsArgs *a = (ReadPixelsArgs *)p;
    if (!a) return;
    if (a->raster) duckdb_free(a->raster);
    if (a->header_cache_dir) duckdb_free(a->header_cache_dir);
    free(a);
}

static SkdTable *run_read_pixels_lazy(void *p, char **err) {
    ReadPixelsArgs *a = (ReadPixelsArgs *)p;
    return skd_read_pixels_bind(
        a->raster, a->has_band, a->band, a->has_bbox, a->min_x, a->min_y, a->max_x, a->max_y,
        a->skip_nodata, a->has_max_pixels, a->max_pixels, a->header_cache_dir, a->allow_http, err);
}

static void read_pixels_bind(duckdb_bind_info info) {
    char *raster = dup_pos_varchar(info, 0, "skarve_read_pixels", "raster");
    if (!raster) return;

    int64_t band = 1;
    bool has_band = get_named_i64(info, "band", &band);
    double min_x = 0.0, min_y = 0.0, max_x = 0.0, max_y = 0.0;
    bool has_minx = get_named_double(info, "min_x", &min_x);
    bool has_miny = get_named_double(info, "min_y", &min_y);
    bool has_maxx = get_named_double(info, "max_x", &max_x);
    bool has_maxy = get_named_double(info, "max_y", &max_y);
    bool any_bbox = has_minx || has_miny || has_maxx || has_maxy;
    bool all_bbox = has_minx && has_miny && has_maxx && has_maxy;
    if (any_bbox && !all_bbox) {
        duckdb_free(raster);
        duckdb_bind_set_error(info, "skarve_read_pixels: specify all four of min_x, min_y, max_x, max_y");
        return;
    }
    bool skip_nodata = false;
    get_named_bool(info, "skip_nodata", &skip_nodata);
    int64_t max_pixels = 0;
    bool has_max_pixels = get_named_i64(info, "max_pixels", &max_pixels);

    duckdb_client_context ctx = NULL;
    duckdb_table_function_get_client_context(info, &ctx);
    SkdSettings cfg;
    read_settings(ctx, &cfg);
    if (ctx) duckdb_destroy_client_context(&ctx);

    ReadPixelsArgs *args = (ReadPixelsArgs *)calloc(1, sizeof(ReadPixelsArgs));
    if (!args) {
        duckdb_free(raster);
        free_settings(&cfg);
        duckdb_bind_set_error(info, "out of memory");
        return;
    }
    args->raster = raster;
    args->header_cache_dir = cfg.header_cache_dir;
    cfg.header_cache_dir = NULL;
    args->allow_http = cfg.allow_http;
    args->has_band = has_band;
    args->band = band;
    args->has_bbox = all_bbox;
    args->min_x = min_x;
    args->min_y = min_y;
    args->max_x = max_x;
    args->max_y = max_y;
    args->skip_nodata = skip_nodata;
    args->has_max_pixels = has_max_pixels;
    args->max_pixels = max_pixels;
    free_settings(&cfg);

    static const char *NAMES[5] = {"row", "col", "x", "y", "value"};
    static const duckdb_type TYPES[5] = {
        DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE
    };
    add_fixed_columns(info, NAMES, TYPES, 5);
    finish_bind_lazy_table(info, run_read_pixels_lazy, args, free_read_pixels_args);
}

/* --- 2.5 skarve_compile_skv (lazy — side-effecting write runs ONCE in init()!) --- */
typedef struct {
    char *source;
    char *output;
    bool has_ce;
    int64_t chunk_edge;
    bool has_bg;
    int64_t band_group;
    char *payload_layout;
    char *codec;
    char *predictor;
    bool has_lvl;
    int64_t level;
    bool has_sum;
    bool summaries;
    bool allow_http;
} CompileSkvArgs;

static void free_compile_skv_args(void *p) {
    CompileSkvArgs *a = (CompileSkvArgs *)p;
    if (!a) return;
    if (a->source) duckdb_free(a->source);
    if (a->output) duckdb_free(a->output);
    if (a->payload_layout) duckdb_free(a->payload_layout);
    if (a->codec) duckdb_free(a->codec);
    if (a->predictor) duckdb_free(a->predictor);
    free(a);
}

static SkdTable *run_compile_skv_lazy(void *p, char **err) {
    CompileSkvArgs *a = (CompileSkvArgs *)p;
    return skd_compile_skv_bind(
        a->source, a->output, a->has_ce, a->chunk_edge, a->has_bg, a->band_group,
        a->payload_layout, a->codec, a->predictor, a->has_lvl, a->level,
        a->has_sum, a->summaries, a->allow_http, err);
}

static void compile_skv_bind(duckdb_bind_info info) {
    char *source = dup_pos_varchar(info, 0, "skarve_compile_skv", "source");
    if (!source) return;
    char *output = dup_pos_varchar(info, 1, "skarve_compile_skv", "output");
    if (!output) {
        duckdb_free(source);
        return;
    }

    duckdb_client_context ctx = NULL;
    duckdb_table_function_get_client_context(info, &ctx);
    SkdSettings cfg;
    read_settings(ctx, &cfg);
    if (ctx) duckdb_destroy_client_context(&ctx);

    CompileSkvArgs *args = (CompileSkvArgs *)calloc(1, sizeof(CompileSkvArgs));
    if (!args) {
        duckdb_free(source);
        duckdb_free(output);
        free_settings(&cfg);
        duckdb_bind_set_error(info, "out of memory");
        return;
    }
    args->source = source;
    args->output = output;
    args->has_ce = get_named_i64(info, "chunk_edge", &args->chunk_edge);
    args->has_bg = get_named_i64(info, "band_group", &args->band_group);
    args->payload_layout = dup_named_varchar(info, "payload_layout");
    args->codec = dup_named_varchar(info, "codec");
    args->predictor = dup_named_varchar(info, "predictor");
    args->has_lvl = get_named_i64(info, "compression_level", &args->level);
    args->has_sum = get_named_bool(info, "summaries", &args->summaries);
    args->allow_http = cfg.allow_http;
    free_settings(&cfg);

    static const char *NAMES[14] = {
        "source", "output", "bytes", "leaf_chunks", "width", "height", "bands",
        "chunk_edge", "payload_layout", "codec", "predictor", "summaries",
        "root_blake3", "elapsed_ms"
    };
    static const duckdb_type TYPES[14] = {
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT,
        DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT,
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_BOOLEAN,
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_DOUBLE
    };
    add_fixed_columns(info, NAMES, TYPES, 14);
    finish_bind_lazy_table(info, run_compile_skv_lazy, args, free_compile_skv_args);
}

/* --- 2.6 skarve_verify_skv (lazy) --- */
typedef struct {
    char *path;
} SinglePathArgs;

static void free_single_path_args(void *p) {
    SinglePathArgs *a = (SinglePathArgs *)p;
    if (!a) return;
    if (a->path) duckdb_free(a->path);
    free(a);
}

static SkdTable *run_verify_skv_lazy(void *p, char **err) {
    SinglePathArgs *a = (SinglePathArgs *)p;
    return skd_verify_skv_bind(a->path, err);
}

static void verify_skv_bind(duckdb_bind_info info) {
    char *path = dup_pos_varchar(info, 0, "skarve_verify_skv", "path");
    if (!path) return;
    SinglePathArgs *args = (SinglePathArgs *)calloc(1, sizeof(SinglePathArgs));
    if (!args) {
        duckdb_free(path);
        duckdb_bind_set_error(info, "out of memory");
        return;
    }
    args->path = path;

    static const char *NAMES[10] = {
        "path", "verified", "version", "bands", "leaf_chunks", "records",
        "summary_states_verified", "decoded_raw_bytes", "root_blake3", "verification_ms"
    };
    static const duckdb_type TYPES[10] = {
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_BOOLEAN, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT,
        DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT,
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_DOUBLE
    };
    add_fixed_columns(info, NAMES, TYPES, 10);
    finish_bind_lazy_table(info, run_verify_skv_lazy, args, free_single_path_args);
}

/* --- 2.7 skarve_export_header (lazy — side-effecting write runs ONCE in init()!) --- */
typedef struct {
    char *source;
    char *output;
    bool include_directory;
    bool allow_http;
} ExportHeaderArgs;

static void free_export_header_args(void *p) {
    ExportHeaderArgs *a = (ExportHeaderArgs *)p;
    if (!a) return;
    if (a->source) duckdb_free(a->source);
    if (a->output) duckdb_free(a->output);
    free(a);
}

static SkdTable *run_export_header_lazy(void *p, char **err) {
    ExportHeaderArgs *a = (ExportHeaderArgs *)p;
    return skd_export_header_bind(a->source, a->output, a->include_directory, a->allow_http, err);
}

static void export_header_bind(duckdb_bind_info info) {
    char *source = dup_pos_varchar(info, 0, "skarve_export_header", "source");
    if (!source) return;
    char *output = dup_pos_varchar(info, 1, "skarve_export_header", "output");
    if (!output) {
        duckdb_free(source);
        return;
    }

    duckdb_client_context ctx = NULL;
    duckdb_table_function_get_client_context(info, &ctx);
    SkdSettings cfg;
    read_settings(ctx, &cfg);
    if (ctx) duckdb_destroy_client_context(&ctx);

    ExportHeaderArgs *args = (ExportHeaderArgs *)calloc(1, sizeof(ExportHeaderArgs));
    if (!args) {
        duckdb_free(source);
        duckdb_free(output);
        free_settings(&cfg);
        duckdb_bind_set_error(info, "out of memory");
        return;
    }
    args->source = source;
    args->output = output;
    get_named_bool(info, "include_directory", &args->include_directory);
    args->allow_http = cfg.allow_http;
    free_settings(&cfg);

    static const char *NAMES[4] = {"source", "output", "bytes", "include_directory"};
    static const duckdb_type TYPES[4] = {
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BOOLEAN
    };
    add_fixed_columns(info, NAMES, TYPES, 4);
    finish_bind_lazy_table(info, run_export_header_lazy, args, free_export_header_args);
}

/* --- 2.8 skarve_zonal_stats (dynamic schema) --- */
static void zonal_stats_bind(duckdb_bind_info info) {
    char *zones = dup_pos_varchar(info, 0, "skarve_zonal_stats", "zones");
    if (!zones) return;
    char *raster = dup_pos_varchar(info, 1, "skarve_zonal_stats", "raster");
    if (!raster) {
        duckdb_free(zones);
        return;
    }

    char *stats = dup_named_varchar(info, "stats");
    char *bands = dup_named_varchar(info, "bands");
    char *include = dup_named_varchar(info, "include");
    char *layer = dup_named_varchar(info, "layer");
    char *crs = dup_named_varchar(info, "crs");
    char *raster_crs = dup_named_varchar(info, "raster_crs");
    char *weights = dup_named_varchar(info, "weights");
    char *invalid = dup_named_varchar(info, "invalid");
    char *names = dup_named_varchar(info, "names");

    bool reproject = false;
    bool has_reproject = get_named_bool(info, "reproject", &reproject);
    double nodata = 0.0;
    bool has_nodata = get_named_double(info, "nodata", &nodata);
    int64_t threads = 0;
    bool has_threads = get_named_i64(info, "threads", &threads);
    bool geometries = false;
    bool has_geometries = get_named_bool(info, "geometries", &geometries);

    duckdb_client_context ctx = NULL;
    duckdb_table_function_get_client_context(info, &ctx);
    SkdSettings cfg;
    read_settings(ctx, &cfg);
    if (ctx) duckdb_destroy_client_context(&ctx);

    SkdZonalStatsParams params = {
        .zones = zones, .raster = raster, .stats = stats, .bands = bands,
        .include = include, .layer = layer, .crs = crs, .raster_crs = raster_crs,
        .has_reproject = has_reproject, .reproject = reproject,
        .has_nodata = has_nodata, .nodata = nodata, .weights = weights,
        .invalid = invalid, .has_threads = has_threads, .threads = threads,
        .names = names, .has_geometries = has_geometries, .geometries = geometries,
    };

    char *err = NULL;
    SkdTable *tbl = skd_zonal_stats_bind(
        &params, cfg.reproject, cfg.invalid, cfg.threads, cfg.header_cache_dir, cfg.allow_http, &err);

    duckdb_free(zones);
    duckdb_free(raster);
    if (stats) duckdb_free(stats);
    if (bands) duckdb_free(bands);
    if (include) duckdb_free(include);
    if (layer) duckdb_free(layer);
    if (crs) duckdb_free(crs);
    if (raster_crs) duckdb_free(raster_crs);
    if (weights) duckdb_free(weights);
    if (invalid) duckdb_free(invalid);
    if (names) duckdb_free(names);
    free_settings(&cfg);

    finish_bind_eager_table(info, tbl, err, "skarve_zonal_stats failed");
}

/* --- 2.9 skarve_prepare_zones (lazy — side-effecting SKZP write runs ONCE in init()!) --- */
typedef struct {
    char *zones;
    char *raster;
    char *output_plan;
    char *include;
    char *layer;
    char *crs;
    bool has_reproject;
    bool reproject;
    char *invalid;
    bool has_threads;
    int64_t threads;
    bool default_reproject;
    char *default_invalid;
    int64_t default_threads;
    char *header_cache_dir;
    bool allow_http;
} PrepareZonesArgs;

static void free_prepare_zones_args(void *p) {
    PrepareZonesArgs *a = (PrepareZonesArgs *)p;
    if (!a) return;
    if (a->zones) duckdb_free(a->zones);
    if (a->raster) duckdb_free(a->raster);
    if (a->output_plan) duckdb_free(a->output_plan);
    if (a->include) duckdb_free(a->include);
    if (a->layer) duckdb_free(a->layer);
    if (a->crs) duckdb_free(a->crs);
    if (a->invalid) duckdb_free(a->invalid);
    if (a->default_invalid) duckdb_free(a->default_invalid);
    if (a->header_cache_dir) duckdb_free(a->header_cache_dir);
    free(a);
}

static SkdTable *run_prepare_zones_lazy(void *p, char **err) {
    PrepareZonesArgs *a = (PrepareZonesArgs *)p;
    SkdPrepareZonesParams params = {
        .zones = a->zones, .raster = a->raster, .output_plan = a->output_plan,
        .include = a->include, .layer = a->layer, .crs = a->crs,
        .has_reproject = a->has_reproject, .reproject = a->reproject,
        .invalid = a->invalid, .has_threads = a->has_threads, .threads = a->threads,
    };
    return skd_prepare_zones_bind(
        &params, a->default_reproject, a->default_invalid, a->default_threads,
        a->header_cache_dir, a->allow_http, err);
}

static void prepare_zones_bind(duckdb_bind_info info) {
    char *zones = dup_pos_varchar(info, 0, "skarve_prepare_zones", "zones");
    if (!zones) return;
    char *raster = dup_pos_varchar(info, 1, "skarve_prepare_zones", "raster");
    if (!raster) {
        duckdb_free(zones);
        return;
    }
    char *output_plan = dup_pos_varchar(info, 2, "skarve_prepare_zones", "output_plan");
    if (!output_plan) {
        duckdb_free(zones);
        duckdb_free(raster);
        return;
    }

    duckdb_client_context ctx = NULL;
    duckdb_table_function_get_client_context(info, &ctx);
    SkdSettings cfg;
    read_settings(ctx, &cfg);
    if (ctx) duckdb_destroy_client_context(&ctx);

    PrepareZonesArgs *args = (PrepareZonesArgs *)calloc(1, sizeof(PrepareZonesArgs));
    if (!args) {
        duckdb_free(zones);
        duckdb_free(raster);
        duckdb_free(output_plan);
        free_settings(&cfg);
        duckdb_bind_set_error(info, "out of memory");
        return;
    }
    args->zones = zones;
    args->raster = raster;
    args->output_plan = output_plan;
    args->include = dup_named_varchar(info, "include");
    args->layer = dup_named_varchar(info, "layer");
    args->crs = dup_named_varchar(info, "crs");
    args->invalid = dup_named_varchar(info, "invalid");
    args->has_reproject = get_named_bool(info, "reproject", &args->reproject);
    args->has_threads = get_named_i64(info, "threads", &args->threads);
    args->default_reproject = cfg.reproject;
    args->default_invalid = cfg.invalid;
    cfg.invalid = NULL;
    args->default_threads = cfg.threads;
    args->header_cache_dir = cfg.header_cache_dir;
    cfg.header_cache_dir = NULL;
    args->allow_http = cfg.allow_http;
    free_settings(&cfg);

    static const char *NAMES[8] = {
        "plan_path", "zones", "touching", "tiles", "bytes", "blake3", "build_ms", "write_ms"
    };
    static const duckdb_type TYPES[8] = {
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT,
        DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_DOUBLE, DUCKDB_TYPE_DOUBLE
    };
    add_fixed_columns(info, NAMES, TYPES, 8);
    finish_bind_lazy_table(info, run_prepare_zones_lazy, args, free_prepare_zones_args);
}

/* --- 2.10 skarve_apply_plan (dynamic schema) --- */
static void apply_plan_bind(duckdb_bind_info info) {
    char *plan_path = dup_pos_varchar(info, 0, "skarve_apply_plan", "plan_path");
    if (!plan_path) return;
    char *raster = dup_pos_varchar(info, 1, "skarve_apply_plan", "raster");
    if (!raster) {
        duckdb_free(plan_path);
        return;
    }

    char *stats = dup_named_varchar(info, "stats");
    char *bands = dup_named_varchar(info, "bands");
    char *weights = dup_named_varchar(info, "weights");
    char *raster_crs = dup_named_varchar(info, "raster_crs");
    char *names = dup_named_varchar(info, "names");
    double nodata = 0.0;
    bool has_nodata = get_named_double(info, "nodata", &nodata);
    int64_t threads = 0;
    bool has_threads = get_named_i64(info, "threads", &threads);
    int64_t max_bytes = 0;
    bool has_max_bytes = get_named_i64(info, "max_bytes", &max_bytes);

    duckdb_client_context ctx = NULL;
    duckdb_table_function_get_client_context(info, &ctx);
    SkdSettings cfg;
    read_settings(ctx, &cfg);
    if (ctx) duckdb_destroy_client_context(&ctx);

    SkdApplyPlanParams params = {
        .plan_path = plan_path, .raster = raster, .stats = stats, .bands = bands,
        .weights = weights, .has_nodata = has_nodata, .nodata = nodata,
        .raster_crs = raster_crs, .names = names, .has_threads = has_threads,
        .threads = threads, .has_max_bytes = has_max_bytes, .max_bytes = max_bytes,
    };

    char *err = NULL;
    SkdTable *tbl = skd_apply_plan_bind(&params, cfg.threads, cfg.header_cache_dir, cfg.allow_http, &err);

    duckdb_free(plan_path);
    duckdb_free(raster);
    if (stats) duckdb_free(stats);
    if (bands) duckdb_free(bands);
    if (weights) duckdb_free(weights);
    if (raster_crs) duckdb_free(raster_crs);
    if (names) duckdb_free(names);
    free_settings(&cfg);

    finish_bind_eager_table(info, tbl, err, "skarve_apply_plan failed");
}

/* --- 2.11 skarve_geoparquet_info (lazy) --- */
static SkdTable *run_geoparquet_info_lazy(void *p, char **err) {
    SinglePathArgs *a = (SinglePathArgs *)p;
    return skd_geoparquet_info_bind(a->path, err);
}

static void geoparquet_info_bind(duckdb_bind_info info) {
    char *source = dup_pos_varchar(info, 0, "skarve_geoparquet_info", "source");
    if (!source) return;
    SinglePathArgs *args = (SinglePathArgs *)calloc(1, sizeof(SinglePathArgs));
    if (!args) {
        duckdb_free(source);
        duckdb_bind_set_error(info, "out of memory");
        return;
    }
    args->path = source;

    static const char *NAMES[15] = {
        "location", "geoparquet_version", "primary_column", "geometry_column",
        "native_geometry", "edges", "crs", "is_crs84", "encoding",
        "row_groups_with_bbox", "has_bbox_covering", "has_page_index",
        "row_groups", "total_rows", "columns_json"
    };
    static const duckdb_type TYPES[15] = {
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR,
        DUCKDB_TYPE_BOOLEAN, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_BOOLEAN,
        DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BOOLEAN, DUCKDB_TYPE_BOOLEAN,
        DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_VARCHAR
    };
    add_fixed_columns(info, NAMES, TYPES, 15);
    finish_bind_lazy_table(info, run_geoparquet_info_lazy, args, free_single_path_args);
}

/* --- 2.12 skarve_query_geoparquet (lazy when writing `output`, eager for dynamic query schema) --- */
typedef struct {
    char *source;
    char *geometry_column;
    char *columns;
    bool has_include_geometry;
    bool include_geometry;
    char *bbox;
    char *polygon;
    char *crs;
    char *filter_crs;
    bool has_reproject_filter;
    bool reproject_filter;
    char *output;
    bool has_limit;
    int64_t limit;
    bool has_prune_row_groups;
    bool prune_row_groups;
    bool has_prune_pages;
    bool prune_pages;
} QueryGeoParquetArgs;

static void free_query_geoparquet_args(void *p) {
    QueryGeoParquetArgs *a = (QueryGeoParquetArgs *)p;
    if (!a) return;
    if (a->source) duckdb_free(a->source);
    if (a->geometry_column) duckdb_free(a->geometry_column);
    if (a->columns) duckdb_free(a->columns);
    if (a->bbox) duckdb_free(a->bbox);
    if (a->polygon) duckdb_free(a->polygon);
    if (a->crs) duckdb_free(a->crs);
    if (a->filter_crs) duckdb_free(a->filter_crs);
    if (a->output) duckdb_free(a->output);
    free(a);
}

static SkdTable *run_query_geoparquet_lazy(void *p, char **err) {
    QueryGeoParquetArgs *a = (QueryGeoParquetArgs *)p;
    SkdQueryGeoParquetParams params = {
        .source = a->source, .geometry_column = a->geometry_column, .columns = a->columns,
        .has_include_geometry = a->has_include_geometry, .include_geometry = a->include_geometry,
        .bbox = a->bbox, .polygon = a->polygon, .crs = a->crs, .filter_crs = a->filter_crs,
        .has_reproject_filter = a->has_reproject_filter, .reproject_filter = a->reproject_filter,
        .output = a->output, .has_limit = a->has_limit, .limit = a->limit,
        .has_prune_row_groups = a->has_prune_row_groups, .prune_row_groups = a->prune_row_groups,
        .has_prune_pages = a->has_prune_pages, .prune_pages = a->prune_pages,
    };
    return skd_query_geoparquet_bind(&params, err);
}

static void query_geoparquet_bind(duckdb_bind_info info) {
    char *source = dup_pos_varchar(info, 0, "skarve_query_geoparquet", "source");
    if (!source) return;

    QueryGeoParquetArgs *args = (QueryGeoParquetArgs *)calloc(1, sizeof(QueryGeoParquetArgs));
    if (!args) {
        duckdb_free(source);
        duckdb_bind_set_error(info, "out of memory");
        return;
    }
    args->source = source;
    args->geometry_column = dup_named_varchar(info, "geometry_column");
    args->columns = dup_named_varchar(info, "columns");
    args->bbox = dup_named_varchar(info, "bbox");
    args->polygon = dup_named_varchar(info, "polygon");
    args->crs = dup_named_varchar(info, "crs");
    args->filter_crs = dup_named_varchar(info, "filter_crs");
    args->output = dup_named_varchar(info, "output");
    args->has_include_geometry = get_named_bool(info, "include_geometry", &args->include_geometry);
    args->has_reproject_filter = get_named_bool(info, "reproject_filter", &args->reproject_filter);
    args->has_limit = get_named_i64(info, "limit", &args->limit);
    args->has_prune_row_groups = get_named_bool(info, "prune_row_groups", &args->prune_row_groups);
    args->has_prune_pages = get_named_bool(info, "prune_pages", &args->prune_pages);

    if (args->output && args->output[0] != '\0') {
        /* File-writing mode: fixed 9-column receipt schema, executes ONCE in init()! */
        static const char *NAMES[9] = {
            "output", "geometry_column", "dataset_crs", "features_scanned",
            "features_matched", "row_groups_total", "row_groups_pruned",
            "pages_pruned", "total_ms"
        };
        static const duckdb_type TYPES[9] = {
            DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_BIGINT,
            DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_BIGINT,
            DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_DOUBLE
        };
        add_fixed_columns(info, NAMES, TYPES, 9);
        finish_bind_lazy_table(info, run_query_geoparquet_lazy, args, free_query_geoparquet_args);
        return;
    }

    char *err = NULL;
    SkdTable *tbl = run_query_geoparquet_lazy(args, &err);
    free_query_geoparquet_args(args);
    finish_bind_eager_table(info, tbl, err, "skarve_query_geoparquet failed");
}

/* ============================================================================
 * 3. Shared WKB chunk extractor & Geometry arg-0 CRS extractor
 * ============================================================================ */

static bool inspect_geom_arg0(duckdb_bind_info info, char **geom_crs_out) {
    *geom_crs_out = NULL;
    duckdb_expression expr0 = duckdb_scalar_function_bind_get_argument(info, 0);
    if (!expr0) {
        duckdb_scalar_function_bind_set_error(info, "skarve: missing geometry argument");
        return false;
    }
    duckdb_logical_type lt0 = duckdb_expression_return_type(expr0);
    duckdb_destroy_expression(&expr0);
    if (!lt0) {
        duckdb_scalar_function_bind_set_error(info, "skarve: unable to inspect geometry argument type");
        return false;
    }
    duckdb_type tid0 = duckdb_get_type_id(lt0);
    if (tid0 == DUCKDB_TYPE_GEOMETRY) {
        *geom_crs_out = duckdb_geometry_type_get_crs(lt0);
    } else if (tid0 != DUCKDB_TYPE_BLOB && tid0 != DUCKDB_TYPE_SQLNULL) {
        duckdb_destroy_logical_type(&lt0);
        duckdb_scalar_function_bind_set_error(
            info, "skarve: first argument must be GEOMETRY or BLOB (WKB)");
        return false;
    }
    duckdb_destroy_logical_type(&lt0);
    return true;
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
    if (col_type) duckdb_destroy_logical_type(&col_type);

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

/* ============================================================================
 * 4. Vectorized Zonal Scalar Bind / Init / Exec
 * ============================================================================ */

enum {
    SCALAR_MODE_STRUCT = 0,
    SCALAR_MODE_STATS_ARG = 1,
    SCALAR_MODE_FIXED_STAT = 2,
    SCALAR_MODE_BANDS = 3
};

static void scalar_zonal_bind_mode(duckdb_bind_info info, int mode, const char *fixed_stat) {
    idx_t argc = duckdb_scalar_function_bind_get_argument_count(info);
    duckdb_client_context ctx = NULL;
    duckdb_scalar_function_get_client_context(info, &ctx);

    char *geom_crs = NULL;
    if (!inspect_geom_arg0(info, &geom_crs)) {
        if (ctx) duckdb_destroy_client_context(&ctx);
        return;
    }

    SkdSettings cfg;
    read_settings(ctx, &cfg);

    duckdb_value v_raster = NULL, v_stats = NULL, v_bands = NULL;
    duckdb_value v_reproject = NULL, v_crs = NULL, v_band = NULL;

    char *raster = NULL, *stats = NULL, *bands_csv = NULL, *explicit_crs = NULL;
    bool has_reproject = false, reproject = false, has_band = false;
    int64_t band = 1;

    if (!fold_scalar_arg(info, ctx, 1, "raster", &v_raster)) goto cleanup;
    if (!v_raster || duckdb_is_null_value(v_raster)) {
        duckdb_scalar_function_bind_set_error(info, "skarve: raster path must not be NULL");
        goto cleanup;
    }
    raster = duckdb_get_varchar(v_raster);

    if (mode == SCALAR_MODE_BANDS) {
        if (!fold_scalar_arg(info, ctx, 2, "stat", &v_stats)) goto cleanup;
        if (!v_stats || duckdb_is_null_value(v_stats)) {
            duckdb_scalar_function_bind_set_error(info, "skarve: stat must not be NULL");
            goto cleanup;
        }
        stats = duckdb_get_varchar(v_stats);
        if (argc > 3) {
            if (!fold_scalar_arg(info, ctx, 3, "bands", &v_bands)) goto cleanup;
            if (v_bands && !duckdb_is_null_value(v_bands)) bands_csv = duckdb_get_varchar(v_bands);
        }
        if (argc > 4) {
            if (!fold_scalar_arg(info, ctx, 4, "reproject", &v_reproject)) goto cleanup;
            if (v_reproject && !duckdb_is_null_value(v_reproject)) {
                has_reproject = true;
                reproject = duckdb_get_bool(v_reproject);
            }
        }
        if (argc > 5) {
            if (!fold_scalar_arg(info, ctx, 5, "crs", &v_crs)) goto cleanup;
            if (v_crs && !duckdb_is_null_value(v_crs)) explicit_crs = duckdb_get_varchar(v_crs);
        }
    } else {
        idx_t next_idx = 2;
        if (mode == SCALAR_MODE_STATS_ARG) {
            if (!fold_scalar_arg(info, ctx, 2, "stats", &v_stats)) goto cleanup;
            if (!v_stats || duckdb_is_null_value(v_stats)) {
                duckdb_scalar_function_bind_set_error(info, "skarve: stats must not be NULL");
                goto cleanup;
            }
            stats = duckdb_get_varchar(v_stats);
            next_idx = 3;
        }
        if (argc > next_idx) {
            if (!fold_scalar_arg(info, ctx, next_idx, "reproject", &v_reproject)) goto cleanup;
            if (v_reproject && !duckdb_is_null_value(v_reproject)) {
                has_reproject = true;
                reproject = duckdb_get_bool(v_reproject);
            }
        }
        if (argc > next_idx + 1) {
            if (!fold_scalar_arg(info, ctx, next_idx + 1, "crs", &v_crs)) goto cleanup;
            if (v_crs && !duckdb_is_null_value(v_crs)) explicit_crs = duckdb_get_varchar(v_crs);
        }
        if (argc > next_idx + 2) {
            if (!fold_scalar_arg(info, ctx, next_idx + 2, "band", &v_band)) goto cleanup;
            if (v_band && !duckdb_is_null_value(v_band)) {
                has_band = true;
                band = duckdb_get_int64(v_band);
            }
        }
    }

    const char *eff_stats = (mode == SCALAR_MODE_FIXED_STAT) ? fixed_stat : stats;
    const char *eff_bands = (mode == SCALAR_MODE_BANDS) ? (bands_csv ? bands_csv : "*") : NULL;

    char *err = NULL;
    SkdScalarBind *bind = skd_scalar_bind(
        raster, geom_crs, explicit_crs,
        has_reproject, reproject, cfg.reproject, cfg.invalid,
        eff_bands, has_band, band, eff_stats,
        cfg.cache_readers, cfg.header_cache_dir, cfg.allow_http, &err);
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
    if (bands_csv) duckdb_free(bands_csv);
    if (explicit_crs) duckdb_free(explicit_crs);
    if (v_raster) duckdb_destroy_value(&v_raster);
    if (v_stats) duckdb_destroy_value(&v_stats);
    if (v_bands) duckdb_destroy_value(&v_bands);
    if (v_reproject) duckdb_destroy_value(&v_reproject);
    if (v_crs) duckdb_destroy_value(&v_crs);
    if (v_band) duckdb_destroy_value(&v_band);
    free_settings(&cfg);
    if (ctx) duckdb_destroy_client_context(&ctx);
}

static void scalar_struct_bind(duckdb_bind_info info) { scalar_zonal_bind_mode(info, SCALAR_MODE_STRUCT, NULL); }
static void scalar_stats_arg_bind(duckdb_bind_info info) { scalar_zonal_bind_mode(info, SCALAR_MODE_STATS_ARG, NULL); }
static void scalar_fixed_stat_bind(duckdb_bind_info info) {
    const char *stat = (const char *)duckdb_scalar_function_bind_get_extra_info(info);
    scalar_zonal_bind_mode(info, SCALAR_MODE_FIXED_STAT, stat);
}
static void scalar_bands_bind(duckdb_bind_info info) { scalar_zonal_bind_mode(info, SCALAR_MODE_BANDS, NULL); }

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

static void scalar_struct_exec(duckdb_function_info info, duckdb_data_chunk input, duckdb_vector output) {
    SkdScalarState *state = (SkdScalarState *)duckdb_scalar_function_get_state(info);
    idx_t count = duckdb_data_chunk_get_size(input);
    if (count == 0) return;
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

    uint8_t *valid_buf = (uint8_t *)calloc((size_t)count * 6, 1);
    if (!valid_buf) {
        free(ptrs);
        free(lens);
        duckdb_scalar_function_set_error(info, "skarve: out of memory");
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
        (double *)duckdb_vector_get_data(v_count), m_count,
        (double *)duckdb_vector_get_data(v_cov), m_cov,
        (double *)duckdb_vector_get_data(v_sum), m_sum,
        (double *)duckdb_vector_get_data(v_mean), m_mean,
        (double *)duckdb_vector_get_data(v_min), m_min,
        (double *)duckdb_vector_get_data(v_max), m_max,
        &err);
    if (!ok) {
        duckdb_scalar_function_set_error(info, err ? err : "skarve_zonal failed");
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

static void scalar_single_exec(duckdb_function_info info, duckdb_data_chunk input, duckdb_vector output) {
    SkdScalarState *state = (SkdScalarState *)duckdb_scalar_function_get_state(info);
    idx_t count = duckdb_data_chunk_get_size(input);
    if (count == 0) return;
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
    uint8_t *valid = (uint8_t *)calloc((size_t)count, 1);
    if (!valid) {
        free(ptrs);
        free(lens);
        duckdb_scalar_function_set_error(info, "skarve: out of memory");
        return;
    }
    double *dst = (double *)duckdb_vector_get_data(output);
    char *err = NULL;
    bool ok = skd_scalar_eval_single(state, (size_t)count, ptrs, lens, dst, valid, &err);
    if (!ok) {
        duckdb_scalar_function_set_error(info, err ? err : "skarve scalar failed");
        skd_free_string(err);
        free(valid);
        free(ptrs);
        free(lens);
        return;
    }
    for (idx_t i = 0; i < count; i++) {
        if (!ptrs[i] || !valid[i]) set_vector_null(output, i);
    }
    free(valid);
    free(ptrs);
    free(lens);
}

static void scalar_map_stats_exec(duckdb_function_info info, duckdb_data_chunk input, duckdb_vector output) {
    SkdScalarState *state = (SkdScalarState *)duckdb_scalar_function_get_state(info);
    idx_t count = duckdb_data_chunk_get_size(input);
    if (count == 0) return;
    if (!state) {
        duckdb_scalar_function_set_error(info, "skarve: uninitialized thread state");
        return;
    }
    size_t ncols = skd_scalar_stat_count(state);
    const uint8_t **ptrs = NULL;
    size_t *lens = NULL;
    if (!extract_wkb_chunk(input, count, &ptrs, &lens)) {
        duckdb_scalar_function_set_error(info, "skarve: out of memory reading WKB chunk");
        return;
    }
    size_t total_cells = (size_t)count * ncols;
    double *vals = (double *)calloc(total_cells ? total_cells : 1, sizeof(double));
    uint8_t *valid = (uint8_t *)calloc(total_cells ? total_cells : 1, 1);
    if (!vals || !valid) {
        free(vals);
        free(valid);
        free(ptrs);
        free(lens);
        duckdb_scalar_function_set_error(info, "skarve: out of memory");
        return;
    }
    char *err = NULL;
    bool ok = skd_scalar_eval_matrix(state, (size_t)count, ptrs, lens, ncols, vals, valid, &err);
    if (!ok) {
        duckdb_scalar_function_set_error(info, err ? err : "skarve_zonal_map failed");
        skd_free_string(err);
        free(vals);
        free(valid);
        free(ptrs);
        free(lens);
        return;
    }

    idx_t non_null_rows = 0;
    for (idx_t i = 0; i < count; i++) {
        if (ptrs[i]) non_null_rows++;
    }
    idx_t total_entries = non_null_rows * (idx_t)ncols;
    duckdb_list_vector_reserve(output, total_entries);
    duckdb_list_vector_set_size(output, total_entries);

    duckdb_list_entry *entries = (duckdb_list_entry *)duckdb_vector_get_data(output);
    duckdb_vector map_struct = duckdb_list_vector_get_child(output);
    duckdb_vector key_vec = duckdb_struct_vector_get_child(map_struct, 0);
    duckdb_vector val_vec = duckdb_struct_vector_get_child(map_struct, 1);
    double *val_dst = (double *)duckdb_vector_get_data(val_vec);

    idx_t cur = 0;
    for (idx_t i = 0; i < count; i++) {
        if (!ptrs[i]) {
            entries[i].offset = cur;
            entries[i].length = 0;
            set_vector_null(output, i);
            continue;
        }
        entries[i].offset = cur;
        entries[i].length = (idx_t)ncols;
        for (size_t c = 0; c < ncols; c++) {
            const char *k = skd_scalar_stat_name(state, c);
            duckdb_vector_assign_string_element_len(key_vec, cur + (idx_t)c, k, (idx_t)strlen(k));
            size_t slot = (size_t)i * ncols + c;
            if (valid[slot]) val_dst[cur + (idx_t)c] = vals[slot];
            else set_vector_null(val_vec, cur + (idx_t)c);
        }
        cur += (idx_t)ncols;
    }

    free(vals);
    free(valid);
    free(ptrs);
    free(lens);
}

static void scalar_map_bands_exec(duckdb_function_info info, duckdb_data_chunk input, duckdb_vector output) {
    SkdScalarState *state = (SkdScalarState *)duckdb_scalar_function_get_state(info);
    idx_t count = duckdb_data_chunk_get_size(input);
    if (count == 0) return;
    if (!state) {
        duckdb_scalar_function_set_error(info, "skarve: uninitialized thread state");
        return;
    }
    size_t nbands = skd_scalar_band_count(state);
    const uint8_t **ptrs = NULL;
    size_t *lens = NULL;
    if (!extract_wkb_chunk(input, count, &ptrs, &lens)) {
        duckdb_scalar_function_set_error(info, "skarve: out of memory reading WKB chunk");
        return;
    }
    size_t total_cells = (size_t)count * nbands;
    double *vals = (double *)calloc(total_cells ? total_cells : 1, sizeof(double));
    uint8_t *valid = (uint8_t *)calloc(total_cells ? total_cells : 1, 1);
    if (!vals || !valid) {
        free(vals);
        free(valid);
        free(ptrs);
        free(lens);
        duckdb_scalar_function_set_error(info, "skarve: out of memory");
        return;
    }
    char *err = NULL;
    bool ok = skd_scalar_eval_matrix(state, (size_t)count, ptrs, lens, nbands, vals, valid, &err);
    if (!ok) {
        duckdb_scalar_function_set_error(info, err ? err : "skarve_zonal_bands failed");
        skd_free_string(err);
        free(vals);
        free(valid);
        free(ptrs);
        free(lens);
        return;
    }

    idx_t non_null_rows = 0;
    for (idx_t i = 0; i < count; i++) {
        if (ptrs[i]) non_null_rows++;
    }
    idx_t total_entries = non_null_rows * (idx_t)nbands;
    duckdb_list_vector_reserve(output, total_entries);
    duckdb_list_vector_set_size(output, total_entries);

    duckdb_list_entry *entries = (duckdb_list_entry *)duckdb_vector_get_data(output);
    duckdb_vector map_struct = duckdb_list_vector_get_child(output);
    duckdb_vector key_vec = duckdb_struct_vector_get_child(map_struct, 0);
    duckdb_vector val_vec = duckdb_struct_vector_get_child(map_struct, 1);
    int64_t *key_dst = (int64_t *)duckdb_vector_get_data(key_vec);
    double *val_dst = (double *)duckdb_vector_get_data(val_vec);

    idx_t cur = 0;
    for (idx_t i = 0; i < count; i++) {
        if (!ptrs[i]) {
            entries[i].offset = cur;
            entries[i].length = 0;
            set_vector_null(output, i);
            continue;
        }
        entries[i].offset = cur;
        entries[i].length = (idx_t)nbands;
        for (size_t b = 0; b < nbands; b++) {
            key_dst[cur + (idx_t)b] = skd_scalar_band_id(state, b);
            size_t slot = (size_t)i * nbands + b;
            if (valid[slot]) val_dst[cur + (idx_t)b] = vals[slot];
            else set_vector_null(val_vec, cur + (idx_t)b);
        }
        cur += (idx_t)nbands;
    }

    free(vals);
    free(valid);
    free(ptrs);
    free(lens);
}

static void scalar_json_exec(duckdb_function_info info, duckdb_data_chunk input, duckdb_vector output) {
    SkdScalarState *state = (SkdScalarState *)duckdb_scalar_function_get_state(info);
    idx_t count = duckdb_data_chunk_get_size(input);
    if (count == 0) return;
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
        duckdb_scalar_function_set_error(info, "skarve: out of memory");
        return;
    }
    char *err = NULL;
    bool ok = skd_scalar_eval_json(state, (size_t)count, ptrs, lens, out_jsons, &err);
    if (!ok) {
        duckdb_scalar_function_set_error(info, err ? err : "skarve_zonal_json failed");
        skd_free_string(err);
        for (idx_t i = 0; i < count; i++) skd_free_string(out_jsons[i]);
        free(out_jsons);
        free(ptrs);
        free(lens);
        return;
    }
    for (idx_t i = 0; i < count; i++) {
        if (!ptrs[i] || !out_jsons[i]) set_vector_null(output, i);
        else duckdb_vector_assign_string_element_len(output, i, out_jsons[i], (idx_t)strlen(out_jsons[i]));
        skd_free_string(out_jsons[i]);
    }
    free(out_jsons);
    free(ptrs);
    free(lens);
}

/* ============================================================================
 * 5. Vectorized Point-on-Raster Sampling (`skarve_sample`, `skarve_sample_bands`)
 * ============================================================================ */

static void sample_bind_common(duckdb_bind_info info, bool is_bands) {
    idx_t argc = duckdb_scalar_function_bind_get_argument_count(info);
    duckdb_client_context ctx = NULL;
    duckdb_scalar_function_get_client_context(info, &ctx);

    char *geom_crs = NULL;
    if (!inspect_geom_arg0(info, &geom_crs)) {
        if (ctx) duckdb_destroy_client_context(&ctx);
        return;
    }

    SkdSettings cfg;
    read_settings(ctx, &cfg);

    duckdb_value v_raster = NULL, v_bands = NULL, v_reproject = NULL, v_crs = NULL, v_band = NULL;
    char *raster = NULL, *bands_csv = NULL, *explicit_crs = NULL;
    bool has_reproject = false, reproject = false, has_band = false;
    int64_t band = 1;

    if (!fold_scalar_arg(info, ctx, 1, "raster", &v_raster)) goto cleanup;
    if (!v_raster || duckdb_is_null_value(v_raster)) {
        duckdb_scalar_function_bind_set_error(info, "skarve_sample: raster path must not be NULL");
        goto cleanup;
    }
    raster = duckdb_get_varchar(v_raster);

    if (is_bands) {
        if (argc > 2) {
            if (!fold_scalar_arg(info, ctx, 2, "bands", &v_bands)) goto cleanup;
            if (v_bands && !duckdb_is_null_value(v_bands)) bands_csv = duckdb_get_varchar(v_bands);
        }
        if (argc > 3) {
            if (!fold_scalar_arg(info, ctx, 3, "reproject", &v_reproject)) goto cleanup;
            if (v_reproject && !duckdb_is_null_value(v_reproject)) {
                has_reproject = true;
                reproject = duckdb_get_bool(v_reproject);
            }
        }
        if (argc > 4) {
            if (!fold_scalar_arg(info, ctx, 4, "crs", &v_crs)) goto cleanup;
            if (v_crs && !duckdb_is_null_value(v_crs)) explicit_crs = duckdb_get_varchar(v_crs);
        }
    } else {
        if (argc > 2) {
            if (!fold_scalar_arg(info, ctx, 2, "reproject", &v_reproject)) goto cleanup;
            if (v_reproject && !duckdb_is_null_value(v_reproject)) {
                has_reproject = true;
                reproject = duckdb_get_bool(v_reproject);
            }
        }
        if (argc > 3) {
            if (!fold_scalar_arg(info, ctx, 3, "crs", &v_crs)) goto cleanup;
            if (v_crs && !duckdb_is_null_value(v_crs)) explicit_crs = duckdb_get_varchar(v_crs);
        }
        if (argc > 4) {
            if (!fold_scalar_arg(info, ctx, 4, "band", &v_band)) goto cleanup;
            if (v_band && !duckdb_is_null_value(v_band)) {
                has_band = true;
                band = duckdb_get_int64(v_band);
            }
        }
    }

    const char *eff_bands = is_bands ? (bands_csv ? bands_csv : "*") : NULL;
    char *err = NULL;
    SkdSampleBind *bind = skd_sample_bind(
        raster, geom_crs, explicit_crs,
        has_reproject, reproject, cfg.reproject,
        eff_bands, has_band, band,
        cfg.cache_readers, cfg.header_cache_dir, cfg.allow_http, &err);
    if (!bind) {
        duckdb_scalar_function_bind_set_error(info, err ? err : "skarve_sample bind failed");
        skd_free_string(err);
        goto cleanup;
    }

    duckdb_scalar_function_set_bind_data(info, bind, skd_sample_bind_free);
    duckdb_scalar_function_set_bind_data_copy(info, skd_sample_bind_copy);

cleanup:
    if (geom_crs) duckdb_free(geom_crs);
    if (raster) duckdb_free(raster);
    if (bands_csv) duckdb_free(bands_csv);
    if (explicit_crs) duckdb_free(explicit_crs);
    if (v_raster) duckdb_destroy_value(&v_raster);
    if (v_bands) duckdb_destroy_value(&v_bands);
    if (v_reproject) duckdb_destroy_value(&v_reproject);
    if (v_crs) duckdb_destroy_value(&v_crs);
    if (v_band) duckdb_destroy_value(&v_band);
    free_settings(&cfg);
    if (ctx) duckdb_destroy_client_context(&ctx);
}

static void sample_single_bind(duckdb_bind_info info) { sample_bind_common(info, false); }
static void sample_bands_bind(duckdb_bind_info info) { sample_bind_common(info, true); }

static void sample_init(duckdb_init_info info) {
    const SkdSampleBind *bind = (const SkdSampleBind *)duckdb_scalar_function_init_get_bind_data(info);
    if (!bind) {
        duckdb_scalar_function_init_set_error(info, "skarve_sample: missing bind data");
        return;
    }
    char *err = NULL;
    SkdSampleState *state = skd_sample_init(bind, &err);
    if (!state) {
        duckdb_scalar_function_init_set_error(info, err ? err : "skarve_sample init failed");
        skd_free_string(err);
        return;
    }
    duckdb_scalar_function_init_set_state(info, state, skd_sample_state_free);
}

static void sample_single_exec(duckdb_function_info info, duckdb_data_chunk input, duckdb_vector output) {
    SkdSampleState *state = (SkdSampleState *)duckdb_scalar_function_get_state(info);
    idx_t count = duckdb_data_chunk_get_size(input);
    if (count == 0) return;
    if (!state) {
        duckdb_scalar_function_set_error(info, "skarve_sample: uninitialized thread state");
        return;
    }
    const uint8_t **ptrs = NULL;
    size_t *lens = NULL;
    if (!extract_wkb_chunk(input, count, &ptrs, &lens)) {
        duckdb_scalar_function_set_error(info, "skarve_sample: out of memory");
        return;
    }
    uint8_t *valid = (uint8_t *)calloc((size_t)count, 1);
    if (!valid) {
        free(ptrs);
        free(lens);
        duckdb_scalar_function_set_error(info, "skarve_sample: out of memory");
        return;
    }
    double *dst = (double *)duckdb_vector_get_data(output);
    char *err = NULL;
    bool ok = skd_sample_eval(state, (size_t)count, ptrs, lens, dst, valid, &err);
    if (!ok) {
        duckdb_scalar_function_set_error(info, err ? err : "skarve_sample failed");
        skd_free_string(err);
        free(valid);
        free(ptrs);
        free(lens);
        return;
    }
    for (idx_t i = 0; i < count; i++) {
        if (!ptrs[i] || !valid[i]) set_vector_null(output, i);
    }
    free(valid);
    free(ptrs);
    free(lens);
}

static void sample_bands_exec(duckdb_function_info info, duckdb_data_chunk input, duckdb_vector output) {
    SkdSampleState *state = (SkdSampleState *)duckdb_scalar_function_get_state(info);
    idx_t count = duckdb_data_chunk_get_size(input);
    if (count == 0) return;
    if (!state) {
        duckdb_scalar_function_set_error(info, "skarve_sample_bands: uninitialized thread state");
        return;
    }
    size_t nbands = skd_sample_band_count(state);
    const uint8_t **ptrs = NULL;
    size_t *lens = NULL;
    if (!extract_wkb_chunk(input, count, &ptrs, &lens)) {
        duckdb_scalar_function_set_error(info, "skarve_sample_bands: out of memory");
        return;
    }
    size_t total_cells = (size_t)count * nbands;
    double *vals = (double *)calloc(total_cells ? total_cells : 1, sizeof(double));
    uint8_t *valid = (uint8_t *)calloc(total_cells ? total_cells : 1, 1);
    if (!vals || !valid) {
        free(vals);
        free(valid);
        free(ptrs);
        free(lens);
        duckdb_scalar_function_set_error(info, "skarve_sample_bands: out of memory");
        return;
    }
    char *err = NULL;
    bool ok = skd_sample_eval(state, (size_t)count, ptrs, lens, vals, valid, &err);
    if (!ok) {
        duckdb_scalar_function_set_error(info, err ? err : "skarve_sample_bands failed");
        skd_free_string(err);
        free(vals);
        free(valid);
        free(ptrs);
        free(lens);
        return;
    }

    idx_t non_null_rows = 0;
    for (idx_t i = 0; i < count; i++) {
        if (ptrs[i]) non_null_rows++;
    }
    idx_t total_entries = non_null_rows * (idx_t)nbands;
    duckdb_list_vector_reserve(output, total_entries);
    duckdb_list_vector_set_size(output, total_entries);

    duckdb_list_entry *entries = (duckdb_list_entry *)duckdb_vector_get_data(output);
    duckdb_vector map_struct = duckdb_list_vector_get_child(output);
    duckdb_vector key_vec = duckdb_struct_vector_get_child(map_struct, 0);
    duckdb_vector val_vec = duckdb_struct_vector_get_child(map_struct, 1);
    int64_t *key_dst = (int64_t *)duckdb_vector_get_data(key_vec);
    double *val_dst = (double *)duckdb_vector_get_data(val_vec);

    idx_t cur = 0;
    for (idx_t i = 0; i < count; i++) {
        if (!ptrs[i]) {
            entries[i].offset = cur;
            entries[i].length = 0;
            set_vector_null(output, i);
            continue;
        }
        entries[i].offset = cur;
        entries[i].length = (idx_t)nbands;
        for (size_t b = 0; b < nbands; b++) {
            key_dst[cur + (idx_t)b] = skd_sample_band_id(state, b);
            size_t slot = (size_t)i * nbands + b;
            if (valid[slot]) val_dst[cur + (idx_t)b] = vals[slot];
            else set_vector_null(val_vec, cur + (idx_t)b);
        }
        cur += (idx_t)nbands;
    }

    free(vals);
    free(valid);
    free(ptrs);
    free(lens);
}

/* ============================================================================
 * 6. Function registration helpers
 * ============================================================================ */

static duckdb_logical_type make_zonal_struct_type(void) {
    static const char *NAMES[6] = {"count", "coverage", "sum", "mean", "min", "max"};
    duckdb_logical_type member_types[6];
    for (int i = 0; i < 6; i++) member_types[i] = duckdb_create_logical_type(DUCKDB_TYPE_DOUBLE);
    duckdb_logical_type st = duckdb_create_struct_type(member_types, NAMES, 6);
    for (int i = 0; i < 6; i++) duckdb_destroy_logical_type(&member_types[i]);
    return st;
}

static duckdb_logical_type make_map_type(duckdb_type kt, duckdb_type vt) {
    duckdb_logical_type tk = duckdb_create_logical_type(kt);
    duckdb_logical_type tv = duckdb_create_logical_type(vt);
    duckdb_logical_type m = duckdb_create_map_type(tk, tv);
    duckdb_destroy_logical_type(&tk);
    duckdb_destroy_logical_type(&tv);
    return m;
}

static bool register_basic_scalars(duckdb_connection conn) {
    {
        duckdb_scalar_function fn = duckdb_create_scalar_function();
        duckdb_scalar_function_set_name(fn, "skarve_version");
        duckdb_logical_type t = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
        duckdb_scalar_function_set_return_type(fn, t);
        duckdb_destroy_logical_type(&t);
        duckdb_scalar_function_set_function(fn, skarve_version_exec);
        duckdb_state st = duckdb_register_scalar_function(conn, fn);
        duckdb_destroy_scalar_function(&fn);
        if (st == DuckDBError) return false;
    }
    {
        duckdb_scalar_function fn = duckdb_create_scalar_function();
        duckdb_scalar_function_set_name(fn, "skarve_cache_clear");
        duckdb_logical_type t = duckdb_create_logical_type(DUCKDB_TYPE_BIGINT);
        duckdb_scalar_function_set_return_type(fn, t);
        duckdb_destroy_logical_type(&t);
        duckdb_scalar_function_set_volatile(fn);
        duckdb_scalar_function_set_function(fn, skarve_cache_clear_exec);
        duckdb_state st = duckdb_register_scalar_function(conn, fn);
        duckdb_destroy_scalar_function(&fn);
        if (st == DuckDBError) return false;
    }
    {
        duckdb_scalar_function fn = duckdb_create_scalar_function();
        duckdb_scalar_function_set_name(fn, "skarve_crs_equal");
        duckdb_logical_type tv = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
        duckdb_logical_type tb = duckdb_create_logical_type(DUCKDB_TYPE_BOOLEAN);
        duckdb_scalar_function_add_parameter(fn, tv);
        duckdb_scalar_function_add_parameter(fn, tv);
        duckdb_scalar_function_set_return_type(fn, tb);
        duckdb_scalar_function_set_special_handling(fn);
        duckdb_scalar_function_set_function(fn, skarve_crs_equal_exec);
        duckdb_state st = duckdb_register_scalar_function(conn, fn);
        duckdb_destroy_logical_type(&tv);
        duckdb_destroy_logical_type(&tb);
        duckdb_destroy_scalar_function(&fn);
        if (st == DuckDBError) return false;
    }
    {
        duckdb_scalar_function fn = duckdb_create_scalar_function();
        duckdb_scalar_function_set_name(fn, "skarve_crs_normalize");
        duckdb_logical_type tv = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
        duckdb_scalar_function_add_parameter(fn, tv);
        duckdb_scalar_function_set_return_type(fn, tv);
        duckdb_scalar_function_set_special_handling(fn);
        duckdb_scalar_function_set_function(fn, skarve_crs_normalize_exec);
        duckdb_state st = duckdb_register_scalar_function(conn, fn);
        duckdb_destroy_logical_type(&tv);
        duckdb_destroy_scalar_function(&fn);
        if (st == DuckDBError) return false;
    }
    return true;
}

static bool register_zonal_arity_2_to_5(duckdb_connection conn, const char *name,
                                        duckdb_logical_type ret_type,
                                        duckdb_scalar_function_bind_t bind_fn,
                                        duckdb_scalar_function_t exec_fn,
                                        void *extra_info) {
    duckdb_scalar_function_set set = duckdb_create_scalar_function_set(name);
    for (int arity = 2; arity <= 5; arity++) {
        duckdb_scalar_function fn = duckdb_create_scalar_function();
        duckdb_scalar_function_set_name(fn, name);
        duckdb_logical_type t_any = duckdb_create_logical_type(DUCKDB_TYPE_ANY);
        duckdb_logical_type t_varchar = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
        duckdb_logical_type t_bool = duckdb_create_logical_type(DUCKDB_TYPE_BOOLEAN);
        duckdb_logical_type t_bigint = duckdb_create_logical_type(DUCKDB_TYPE_BIGINT);

        duckdb_scalar_function_add_parameter(fn, t_any);
        duckdb_scalar_function_add_parameter(fn, t_varchar);
        if (arity >= 3) duckdb_scalar_function_add_parameter(fn, t_bool);
        if (arity >= 4) duckdb_scalar_function_add_parameter(fn, t_varchar);
        if (arity >= 5) duckdb_scalar_function_add_parameter(fn, t_bigint);

        duckdb_scalar_function_set_return_type(fn, ret_type);
        duckdb_scalar_function_set_special_handling(fn);
        if (extra_info) duckdb_scalar_function_set_extra_info(fn, extra_info, NULL);
        duckdb_scalar_function_set_bind(fn, bind_fn);
        duckdb_scalar_function_set_init(fn, scalar_zonal_init);
        duckdb_scalar_function_set_function(fn, exec_fn);

        duckdb_add_scalar_function_to_set(set, fn);
        duckdb_destroy_scalar_function(&fn);
        duckdb_destroy_logical_type(&t_any);
        duckdb_destroy_logical_type(&t_varchar);
        duckdb_destroy_logical_type(&t_bool);
        duckdb_destroy_logical_type(&t_bigint);
    }
    duckdb_state st = duckdb_register_scalar_function_set(conn, set);
    duckdb_destroy_scalar_function_set(&set);
    return st == DuckDBSuccess;
}

static bool register_zonal_arity_3_to_6(duckdb_connection conn, const char *name,
                                        duckdb_logical_type ret_type,
                                        duckdb_scalar_function_bind_t bind_fn,
                                        duckdb_scalar_function_t exec_fn,
                                        bool is_bands_sig) {
    duckdb_scalar_function_set set = duckdb_create_scalar_function_set(name);
    for (int arity = 3; arity <= 6; arity++) {
        duckdb_scalar_function fn = duckdb_create_scalar_function();
        duckdb_scalar_function_set_name(fn, name);
        duckdb_logical_type t_any = duckdb_create_logical_type(DUCKDB_TYPE_ANY);
        duckdb_logical_type t_varchar = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
        duckdb_logical_type t_bool = duckdb_create_logical_type(DUCKDB_TYPE_BOOLEAN);
        duckdb_logical_type t_bigint = duckdb_create_logical_type(DUCKDB_TYPE_BIGINT);

        duckdb_scalar_function_add_parameter(fn, t_any);
        duckdb_scalar_function_add_parameter(fn, t_varchar);
        duckdb_scalar_function_add_parameter(fn, t_varchar);
        if (is_bands_sig) {
            if (arity >= 4) duckdb_scalar_function_add_parameter(fn, t_varchar);
            if (arity >= 5) duckdb_scalar_function_add_parameter(fn, t_bool);
            if (arity >= 6) duckdb_scalar_function_add_parameter(fn, t_varchar);
        } else {
            if (arity >= 4) duckdb_scalar_function_add_parameter(fn, t_bool);
            if (arity >= 5) duckdb_scalar_function_add_parameter(fn, t_varchar);
            if (arity >= 6) duckdb_scalar_function_add_parameter(fn, t_bigint);
        }

        duckdb_scalar_function_set_return_type(fn, ret_type);
        duckdb_scalar_function_set_special_handling(fn);
        duckdb_scalar_function_set_bind(fn, bind_fn);
        duckdb_scalar_function_set_init(fn, scalar_zonal_init);
        duckdb_scalar_function_set_function(fn, exec_fn);

        duckdb_add_scalar_function_to_set(set, fn);
        duckdb_destroy_scalar_function(&fn);
        duckdb_destroy_logical_type(&t_any);
        duckdb_destroy_logical_type(&t_varchar);
        duckdb_destroy_logical_type(&t_bool);
        duckdb_destroy_logical_type(&t_bigint);
    }
    duckdb_state st = duckdb_register_scalar_function_set(conn, set);
    duckdb_destroy_scalar_function_set(&set);
    return st == DuckDBSuccess;
}

static bool register_sample_sets(duckdb_connection conn) {
    {
        duckdb_scalar_function_set set = duckdb_create_scalar_function_set("skarve_sample");
        duckdb_logical_type t_ret = duckdb_create_logical_type(DUCKDB_TYPE_DOUBLE);
        for (int arity = 2; arity <= 5; arity++) {
            duckdb_scalar_function fn = duckdb_create_scalar_function();
            duckdb_scalar_function_set_name(fn, "skarve_sample");
            duckdb_logical_type t_any = duckdb_create_logical_type(DUCKDB_TYPE_ANY);
            duckdb_logical_type t_varchar = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
            duckdb_logical_type t_bool = duckdb_create_logical_type(DUCKDB_TYPE_BOOLEAN);
            duckdb_logical_type t_bigint = duckdb_create_logical_type(DUCKDB_TYPE_BIGINT);

            duckdb_scalar_function_add_parameter(fn, t_any);
            duckdb_scalar_function_add_parameter(fn, t_varchar);
            if (arity >= 3) duckdb_scalar_function_add_parameter(fn, t_bool);
            if (arity >= 4) duckdb_scalar_function_add_parameter(fn, t_varchar);
            if (arity >= 5) duckdb_scalar_function_add_parameter(fn, t_bigint);

            duckdb_scalar_function_set_return_type(fn, t_ret);
            duckdb_scalar_function_set_special_handling(fn);
            duckdb_scalar_function_set_bind(fn, sample_single_bind);
            duckdb_scalar_function_set_init(fn, sample_init);
            duckdb_scalar_function_set_function(fn, sample_single_exec);
            duckdb_add_scalar_function_to_set(set, fn);

            duckdb_destroy_scalar_function(&fn);
            duckdb_destroy_logical_type(&t_any);
            duckdb_destroy_logical_type(&t_varchar);
            duckdb_destroy_logical_type(&t_bool);
            duckdb_destroy_logical_type(&t_bigint);
        }
        duckdb_state st = duckdb_register_scalar_function_set(conn, set);
        duckdb_destroy_logical_type(&t_ret);
        duckdb_destroy_scalar_function_set(&set);
        if (st == DuckDBError) return false;
    }

    {
        duckdb_scalar_function_set set = duckdb_create_scalar_function_set("skarve_sample_bands");
        duckdb_logical_type t_ret = make_map_type(DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_DOUBLE);
        for (int arity = 2; arity <= 5; arity++) {
            duckdb_scalar_function fn = duckdb_create_scalar_function();
            duckdb_scalar_function_set_name(fn, "skarve_sample_bands");
            duckdb_logical_type t_any = duckdb_create_logical_type(DUCKDB_TYPE_ANY);
            duckdb_logical_type t_varchar = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
            duckdb_logical_type t_bool = duckdb_create_logical_type(DUCKDB_TYPE_BOOLEAN);

            duckdb_scalar_function_add_parameter(fn, t_any);
            duckdb_scalar_function_add_parameter(fn, t_varchar);
            if (arity >= 3) duckdb_scalar_function_add_parameter(fn, t_varchar);
            if (arity >= 4) duckdb_scalar_function_add_parameter(fn, t_bool);
            if (arity >= 5) duckdb_scalar_function_add_parameter(fn, t_varchar);

            duckdb_scalar_function_set_return_type(fn, t_ret);
            duckdb_scalar_function_set_special_handling(fn);
            duckdb_scalar_function_set_bind(fn, sample_bands_bind);
            duckdb_scalar_function_set_init(fn, sample_init);
            duckdb_scalar_function_set_function(fn, sample_bands_exec);
            duckdb_add_scalar_function_to_set(set, fn);

            duckdb_destroy_scalar_function(&fn);
            duckdb_destroy_logical_type(&t_any);
            duckdb_destroy_logical_type(&t_varchar);
            duckdb_destroy_logical_type(&t_bool);
        }
        duckdb_state st = duckdb_register_scalar_function_set(conn, set);
        duckdb_destroy_logical_type(&t_ret);
        duckdb_destroy_scalar_function_set(&set);
        if (st == DuckDBError) return false;
    }
    return true;
}

static bool register_all_table_functions(duckdb_connection conn) {
    duckdb_logical_type tv = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
    duckdb_logical_type tb = duckdb_create_logical_type(DUCKDB_TYPE_BOOLEAN);
    duckdb_logical_type td = duckdb_create_logical_type(DUCKDB_TYPE_DOUBLE);
    duckdb_logical_type ti = duckdb_create_logical_type(DUCKDB_TYPE_BIGINT);
    bool ok = true;

    /* 1. skarve_raster_info */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_raster_info");
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_set_bind(tf, raster_info_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }
    /* 2. skarve_stats_list */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_stats_list");
        duckdb_table_function_set_bind(tf, stats_list_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }
    /* 3. skarve_cache_info */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_cache_info");
        duckdb_table_function_set_bind(tf, cache_info_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }
    /* 4. skarve_read_pixels */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_read_pixels");
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_named_parameter(tf, "band", ti);
        duckdb_table_function_add_named_parameter(tf, "min_x", td);
        duckdb_table_function_add_named_parameter(tf, "min_y", td);
        duckdb_table_function_add_named_parameter(tf, "max_x", td);
        duckdb_table_function_add_named_parameter(tf, "max_y", td);
        duckdb_table_function_add_named_parameter(tf, "skip_nodata", tb);
        duckdb_table_function_add_named_parameter(tf, "max_pixels", ti);
        duckdb_table_function_set_bind(tf, read_pixels_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }
    /* 5. skarve_compile_skv */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_compile_skv");
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_named_parameter(tf, "chunk_edge", ti);
        duckdb_table_function_add_named_parameter(tf, "band_group", ti);
        duckdb_table_function_add_named_parameter(tf, "payload_layout", tv);
        duckdb_table_function_add_named_parameter(tf, "codec", tv);
        duckdb_table_function_add_named_parameter(tf, "predictor", tv);
        duckdb_table_function_add_named_parameter(tf, "compression_level", ti);
        duckdb_table_function_add_named_parameter(tf, "summaries", tb);
        duckdb_table_function_set_bind(tf, compile_skv_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }
    /* 6. skarve_verify_skv */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_verify_skv");
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_set_bind(tf, verify_skv_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }
    /* 7. skarve_export_header */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_export_header");
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_named_parameter(tf, "include_directory", tb);
        duckdb_table_function_set_bind(tf, export_header_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }
    /* 8. skarve_zonal_stats */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_zonal_stats");
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_named_parameter(tf, "stats", tv);
        duckdb_table_function_add_named_parameter(tf, "bands", tv);
        duckdb_table_function_add_named_parameter(tf, "include", tv);
        duckdb_table_function_add_named_parameter(tf, "layer", tv);
        duckdb_table_function_add_named_parameter(tf, "crs", tv);
        duckdb_table_function_add_named_parameter(tf, "raster_crs", tv);
        duckdb_table_function_add_named_parameter(tf, "reproject", tb);
        duckdb_table_function_add_named_parameter(tf, "nodata", td);
        duckdb_table_function_add_named_parameter(tf, "weights", tv);
        duckdb_table_function_add_named_parameter(tf, "invalid", tv);
        duckdb_table_function_add_named_parameter(tf, "threads", ti);
        duckdb_table_function_add_named_parameter(tf, "names", tv);
        duckdb_table_function_add_named_parameter(tf, "geometries", tb);
        duckdb_table_function_set_bind(tf, zonal_stats_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }
    /* 9. skarve_prepare_zones */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_prepare_zones");
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_named_parameter(tf, "include", tv);
        duckdb_table_function_add_named_parameter(tf, "layer", tv);
        duckdb_table_function_add_named_parameter(tf, "crs", tv);
        duckdb_table_function_add_named_parameter(tf, "reproject", tb);
        duckdb_table_function_add_named_parameter(tf, "invalid", tv);
        duckdb_table_function_add_named_parameter(tf, "threads", ti);
        duckdb_table_function_set_bind(tf, prepare_zones_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }
    /* 10. skarve_apply_plan */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_apply_plan");
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_named_parameter(tf, "stats", tv);
        duckdb_table_function_add_named_parameter(tf, "bands", tv);
        duckdb_table_function_add_named_parameter(tf, "weights", tv);
        duckdb_table_function_add_named_parameter(tf, "nodata", td);
        duckdb_table_function_add_named_parameter(tf, "raster_crs", tv);
        duckdb_table_function_add_named_parameter(tf, "names", tv);
        duckdb_table_function_add_named_parameter(tf, "threads", ti);
        duckdb_table_function_add_named_parameter(tf, "max_bytes", ti);
        duckdb_table_function_set_bind(tf, apply_plan_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }
    /* 11. skarve_geoparquet_info */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_geoparquet_info");
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_set_bind(tf, geoparquet_info_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }
    /* 12. skarve_query_geoparquet */
    if (ok) {
        duckdb_table_function tf = duckdb_create_table_function();
        duckdb_table_function_set_name(tf, "skarve_query_geoparquet");
        duckdb_table_function_add_parameter(tf, tv);
        duckdb_table_function_add_named_parameter(tf, "geometry_column", tv);
        duckdb_table_function_add_named_parameter(tf, "columns", tv);
        duckdb_table_function_add_named_parameter(tf, "include_geometry", tb);
        duckdb_table_function_add_named_parameter(tf, "bbox", tv);
        duckdb_table_function_add_named_parameter(tf, "polygon", tv);
        duckdb_table_function_add_named_parameter(tf, "crs", tv);
        duckdb_table_function_add_named_parameter(tf, "filter_crs", tv);
        duckdb_table_function_add_named_parameter(tf, "reproject_filter", tb);
        duckdb_table_function_add_named_parameter(tf, "output", tv);
        duckdb_table_function_add_named_parameter(tf, "limit", ti);
        duckdb_table_function_add_named_parameter(tf, "prune_row_groups", tb);
        duckdb_table_function_add_named_parameter(tf, "prune_pages", tb);
        duckdb_table_function_set_bind(tf, query_geoparquet_bind);
        duckdb_table_function_set_init(tf, unified_table_init);
        duckdb_table_function_set_function(tf, unified_table_exec);
        ok = (duckdb_register_table_function(conn, tf) == DuckDBSuccess);
        duckdb_destroy_table_function(&tf);
    }

    duckdb_destroy_logical_type(&tv);
    duckdb_destroy_logical_type(&tb);
    duckdb_destroy_logical_type(&td);
    duckdb_destroy_logical_type(&ti);
    return ok;
}

static bool register_all_zonal_scalars(duckdb_connection conn) {
    duckdb_logical_type t_struct = make_zonal_struct_type();
    duckdb_logical_type t_map_str = make_map_type(DUCKDB_TYPE_VARCHAR, DUCKDB_TYPE_DOUBLE);
    duckdb_logical_type t_map_i64 = make_map_type(DUCKDB_TYPE_BIGINT, DUCKDB_TYPE_DOUBLE);
    duckdb_logical_type t_varchar = duckdb_create_logical_type(DUCKDB_TYPE_VARCHAR);
    duckdb_logical_type t_double = duckdb_create_logical_type(DUCKDB_TYPE_DOUBLE);

    bool ok = true;
    ok = ok && register_zonal_arity_2_to_5(
                   conn, "skarve_zonal", t_struct, scalar_struct_bind, scalar_struct_exec, NULL);
    ok = ok && register_zonal_arity_3_to_6(
                   conn, "skarve_zonal_map", t_map_str, scalar_stats_arg_bind, scalar_map_stats_exec, false);
    ok = ok && register_zonal_arity_3_to_6(
                   conn, "skarve_zonal_bands", t_map_i64, scalar_bands_bind, scalar_map_bands_exec, true);
    ok = ok && register_zonal_arity_3_to_6(
                   conn, "skarve_zonal_json", t_varchar, scalar_stats_arg_bind, scalar_json_exec, false);
    ok = ok && register_zonal_arity_3_to_6(
                   conn, "skarve_stat", t_double, scalar_stats_arg_bind, scalar_single_exec, false);

    static const char *SHORTHANDS[6][2] = {
        {"skarve_sum", "sum"},
        {"skarve_mean", "mean"},
        {"skarve_min", "min"},
        {"skarve_max", "max"},
        {"skarve_count", "count"},
        {"skarve_median", "median"},
    };
    for (int i = 0; i < 6 && ok; i++) {
        ok = register_zonal_arity_2_to_5(
            conn, SHORTHANDS[i][0], t_double, scalar_fixed_stat_bind, scalar_single_exec,
            (void *)SHORTHANDS[i][1]);
    }

    duckdb_destroy_logical_type(&t_struct);
    duckdb_destroy_logical_type(&t_map_str);
    duckdb_destroy_logical_type(&t_map_i64);
    duckdb_destroy_logical_type(&t_varchar);
    duckdb_destroy_logical_type(&t_double);
    return ok;
}

/* ============================================================================
 * 7. Extension Entrypoint (invoked by Rust `skarve_init_c_api`)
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
    if (!register_config_options(conn)) failed = "config options";
    else if (!register_basic_scalars(conn)) failed = "basic scalar functions";
    else if (!register_all_table_functions(conn)) failed = "table functions";
    else if (!register_all_zonal_scalars(conn)) failed = "zonal scalar functions";
    else if (!register_sample_sets(conn)) failed = "point sampling functions";

    duckdb_disconnect(&conn);
    if (failed) {
        char msg[160];
        snprintf(msg, sizeof(msg), "skarve: failed to register %s", failed);
        access->set_error(info, msg);
        return false;
    }
    return true;
}
