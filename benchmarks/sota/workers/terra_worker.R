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

t0 <- as.numeric(Sys.time())
c0 <- sum(proc.time()[c("user.self", "sys.self")])

r <- rast(raster_path)
if (bands_arg != "all") {
  b_idx <- as.integer(strsplit(bands_arg, ",")[[1]]) + 1L
  r <- r[[b_idx]]
}
nbands <- nlyr(r)

v <- vect(zones_path)
zone_ids <- as.character(v$zone_id)
if (!length(zone_ids) || anyNA(zone_ids) || any(!nzchar(zone_ids)) || anyDuplicated(zone_ids)) {
  stop("Expected one unique zone_id for every input")
}
if (mode == "single") {
  v <- v[1]
  zone_ids <- zone_ids[1]
}

get_sums <- function(image, zones) {
  values <- extract(image, zones, fun = "sum", exact = TRUE, na.rm = TRUE, ID = TRUE)
  if (!identical(as.integer(values$ID), seq_len(nrow(zones))) || ncol(values) != nlyr(image) + 1L) {
    stop("Missing terra sum rows or bands")
  }
  for (bi in seq_len(nlyr(image))) {
    val <- values[[bi + 1L]]
    if (!is.numeric(val) || any(is.infinite(val))) stop("Unexpected infinite or categorical sum")
    # terra can return NaN for a polygon completely outside the raster.
    # Verify an empty intersection before assigning the empty sum.
    for (zi in which(is.na(val))) {
      samples <- get_cells(image[[bi]], zones[zi,])
      if (any(is.finite(samples[[2L]]) & samples$fraction > 0, na.rm = TRUE)) {
        stop("Unexpected missing sum on valid support")
      }
      values[zi, bi + 1L] <- 0.0
    }
  }
  values
}

get_cells <- function(image, zones) {
  # Never do arithmetic on a factor or on palette labels.
  values <- as.data.frame(extract(image, zones, exact = TRUE, ID = TRUE, raw = TRUE))
  if (!all(c("ID", "fraction") %in% names(values)) || ncol(values) != nlyr(image) + 2L ||
      !all(values$ID %in% seq_len(nrow(zones))) || !all(vapply(values, is.numeric, logical(1)))) {
    stop("Missing terra coverage, IDs or numeric bands")
  }
  values
}

compute_exact_df <- function(df, n_zones, n_bands, profile) {
  # df has columns: ID, band_1..band_K, fraction
  frac <- df[["fraction"]]
  ids <- df[["ID"]]
  keep <- which(is.finite(frac) & frac > 0)
  groups <- split(keep, factor(ids[keep], levels = seq_len(n_zones)))
  rows <- vector("list", n_zones)
  for (zi in seq_len(n_zones)) {
    sel <- groups[[zi]]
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
    tq0 <- as.numeric(Sys.time())
    vi <- v[i]
    if (stat_profile == "sum_only") {
      res <- get_sums(r, vi)
      b_list <- lapply(seq_len(nbands), function(bi) {
        val <- res[1, bi + 1L]
        list(sum = as.numeric(val))
      })
      row_i <- list(zone_id = zone_ids[i], bands = b_list)
    } else {
      df <- get_cells(r, vi)
      row_i <- compute_exact_df(df, 1L, nbands, stat_profile)[[1]]
      row_i$zone_id <- zone_ids[i]
    }
    per_query_ms[i] <- round((as.numeric(Sys.time()) - tq0) * 1000.0, 4)
    if (return_rows) rows[[i]] <- row_i
  }
} else {
  if (stat_profile == "sum_only") {
    res <- get_sums(r, v)
    computed <- vector("list", length(zone_ids))
    for (zi in seq_along(zone_ids)) {
      b_list <- lapply(seq_len(nbands), function(bi) {
        val <- res[zi, bi + 1L]
        list(sum = as.numeric(val))
      })
      computed[[zi]] <- list(zone_id = zone_ids[zi], bands = b_list)
    }
    if (return_rows) rows <- computed
  } else {
    df <- get_cells(r, v)
    computed <- compute_exact_df(df, length(zone_ids), nbands, stat_profile)
    if (return_rows) rows <- computed
  }
}

compute_wall_ms <- (as.numeric(Sys.time()) - t0) * 1000.0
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
cat(toJSON(out, auto_unbox = TRUE, digits = I(17), na = "null", null = "null"), "\n")
