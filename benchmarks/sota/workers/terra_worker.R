#!/usr/bin/env Rscript
# Process-isolated R terra::extract(..., exact=TRUE) benchmark worker.

t_proc_start <- proc.time()[["elapsed"]]

suppressPackageStartupMessages({
  library(terra)
  library(jsonlite)
})

args <- commandArgs(trailingOnly = TRUE)
get_arg <- function(flag, default = NULL) {
  idx <- which(args == flag)
  if (length(idx) == 0) return(default)
  if (idx[1] == length(args)) return(TRUE)
  args[idx[1] + 1]
}
has_flag <- function(flag) flag %in% args

engine_name <- get_arg("--engine", "terra-exact")
raster_path <- get_arg("--raster")
zones_path <- get_arg("--zones-gpkg", get_arg("--zones-geojson"))
mode <- get_arg("--mode", "single")
stat_profile <- get_arg("--stat-profile", "standard5")
bands_arg <- get_arg("--bands", "all")
return_rows <- has_flag("--return-rows")

read_vmhwm_mib <- function() {
  lines <- tryCatch(readLines("/proc/self/status", warn = FALSE), error = function(e) character())
  m <- grep("^VmHWM:", lines, value = TRUE)
  if (length(m) > 0) {
    kb <- as.numeric(gsub("[^0-9]", "", m[1]))
    return(round(kb / 1024.0, 2))
  }
  NA_real_
}

if (grepl("^https?://", raster_path)) {
  raster_path <- paste0("/vsicurl/", raster_path)
}

terraOptions(progress = 0)

t0 <- proc.time()[["elapsed"]]
c0 <- sum(proc.time()[c("user.self", "sys.self")])

r <- rast(raster_path)
if (bands_arg != "all") {
  b_idx <- as.integer(strsplit(bands_arg, ",")[[1]]) + 1L
  r <- r[[b_idx]]
}
nbands <- nlyr(r)

v <- vect(zones_path)
zone_ids <- as.character(v$zone_id)
if (mode == "single") {
  v <- v[1]
  zone_ids <- zone_ids[1]
}

compute_exact_df <- function(df, n_zones, n_bands, profile) {
  # df has columns: ID, band_1..band_K, fraction
  frac <- df[["fraction"]]
  ids <- df[["ID"]]
  rows <- vector("list", n_zones)
  for (zi in seq_len(n_zones)) {
    sel <- which(ids == zi & !is.na(frac) & frac > 0)
    b_list <- vector("list", n_bands)
    for (bi in seq_len(n_bands)) {
      vals <- df[sel, bi + 1L]
      f <- frac[sel]
      ok <- !is.na(vals) & is.finite(vals)
      vals <- vals[ok]
      f <- f[ok]
      if (length(vals) == 0L) {
        if (profile == "sum_only") {
          b_list[[bi]] <- list(sum = 0.0)
        } else {
          b_list[[bi]] <- list(sum = 0.0, support = 0.0, mean = NULL, min = NULL, max = NULL)
        }
      } else {
        s <- sum(vals * f)
        sup <- sum(f)
        if (profile == "sum_only") {
          b_list[[bi]] <- list(sum = s)
        } else {
          b_list[[bi]] <- list(
            sum = s,
            support = sup,
            mean = if (sup > 0) s / sup else NULL,
            min = min(vals),
            max = max(vals)
          )
        }
      }
    }
    rows[[zi]] <- list(zone_id = zone_ids[zi], bands = b_list)
  }
  rows
}

rows <- list()
per_query_ms <- numeric(0)

if (stat_profile == "quantile") {
  cat(toJSON(list(engine = engine_name, ok = FALSE, unsupported = TRUE, reason = "terra exact=TRUE does not provide native weighted quantiles"), auto_unbox = TRUE), "\n")
  quit(save = "no", status = 0)
}

if (mode == "repeated") {
  per_query_ms <- numeric(length(zone_ids))
  for (i in seq_along(zone_ids)) {
    tq0 <- proc.time()[["elapsed"]]
    vi <- v[i]
    if (stat_profile == "sum_only") {
      res <- extract(r, vi, fun = "sum", exact = TRUE, na.rm = TRUE, ID = TRUE)
      b_list <- lapply(seq_len(nbands), function(bi) {
        val <- res[1, bi + 1L]
        list(sum = if (is.na(val) || !is.finite(val)) 0.0 else as.numeric(val))
      })
      row_i <- list(zone_id = zone_ids[i], bands = b_list)
    } else {
      df <- extract(r, vi, exact = TRUE, ID = TRUE)
      row_i <- compute_exact_df(df, 1L, nbands, stat_profile)[[1]]
      row_i$zone_id <- zone_ids[i]
    }
    per_query_ms[i] <- round((proc.time()[["elapsed"]] - tq0) * 1000.0, 4)
    if (return_rows) rows[[i]] <- row_i
  }
} else {
  if (stat_profile == "sum_only") {
    res <- extract(r, v, fun = "sum", exact = TRUE, na.rm = TRUE, ID = TRUE)
    computed <- vector("list", length(zone_ids))
    for (zi in seq_along(zone_ids)) {
      b_list <- lapply(seq_len(nbands), function(bi) {
        val <- res[zi, bi + 1L]
        list(sum = if (is.na(val) || !is.finite(val)) 0.0 else as.numeric(val))
      })
      computed[[zi]] <- list(zone_id = zone_ids[zi], bands = b_list)
    }
    if (return_rows) rows <- computed
  } else {
    df <- extract(r, v, exact = TRUE, ID = TRUE)
    computed <- compute_exact_df(df, length(zone_ids), nbands, stat_profile)
    if (return_rows) rows <- computed
  }
}

compute_wall_ms <- (proc.time()[["elapsed"]] - t0) * 1000.0
cpu_ms <- (sum(proc.time()[c("user.self", "sys.self")]) - c0) * 1000.0
total_wall_ms <- (proc.time()[["elapsed"]] - t_proc_start) * 1000.0
peak_rss_mib <- read_vmhwm_mib()

out <- list(
  engine = engine_name,
  ok = TRUE,
  compute_wall_ms = round(compute_wall_ms, 4),
  total_wall_ms = round(total_wall_ms, 4),
  cpu_ms = round(cpu_ms, 4),
  peak_rss_mib = peak_rss_mib,
  zone_count = length(zone_ids),
  per_query_ms = as.list(per_query_ms),
  extra = list(terra_version = as.character(packageVersion("terra")))
)
if (return_rows) {
  out$rows <- rows
}
cat(toJSON(out, auto_unbox = TRUE, digits = 12, na = "null", null = "null"), "\n")
