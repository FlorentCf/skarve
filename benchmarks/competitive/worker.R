#!/usr/bin/env Rscript
# A worker receives the same GeoPackage, field order and pixel grid as the Python workers.
suppressPackageStartupMessages({
    library(jsonlite)
    library(terra)
})
cfg <- fromJSON(commandArgs(trailingOnly = TRUE)[1])
if (cfg$engine == "exactextractr-dev") {
    stopifnot(as.character(packageVersion("exactextractr")) == "0.11.0")
    cfg$engine <- "exactextractr"
}
if (startsWith(cfg$engine, "terra-latest") && as.character(packageVersion("terra")) != "1.9.67") {
    stop("Expected isolated terra 1.9-67")
}
if (cfg$engine == "exactextractr") suppressPackageStartupMessages({
    library(exactextractr)
    library(sf)
})
if (cfg$engine %in% c("controlledburn","gridburn","cbr")) suppressPackageStartupMessages({
    library(cfg$engine,character.only=TRUE)
    library(sf)
    script <- sub("^--file=", "", grep("^--file=", commandArgs(), value=TRUE))
    source(file.path(dirname(script), "burn.R"))
})
terraOptions(progress = 0)
if (!is.null(cfg$rank_recipe)) {
    script <- sub("^--file=", "", grep("^--file=", commandArgs(), value=TRUE))
    source(file.path(dirname(script), "rank_api.R"))
}
fields <- cfg$fields
nb <- cfg$bands
segment <- cfg$boundary == "persistent"
planar <- endsWith(cfg$engine, "-grid")
read_zones <- function() {
    if (cfg$engine %in% c("exactextractr","controlledburn","gridburn","cbr")) return(st_read(cfg$zones, quiet = TRUE))
    v <- vect(cfg$zones)
    # Already co-registered. A missing CRS selects planar weights without
    # moving a vertex, changing the numerical grid or resampling the raster.
    if (planar) crs(v) <- ""
    v
}
read_image <- function() {
    image <- rast(cfg$raster)
    if (planar) crs(image) <- ""
    names(image) <- paste0("band_", seq_len(nb))
    image
}
prepare <- cfg$boundary %in% c("prepared","resident") || segment
if (prepare) saved <- read_zones()
if (startsWith(cfg$raster, "http://127.0.0.1:")) cfg$raster <- paste0("/vsicurl/", cfg$raster)
if (cfg$boundary == "resident") {
    session <- read_image()
}

compute <- function(image, v) {
    if (!is.null(cfg$rank_recipe)) return(rank_table(image, v))
    ids <- as.character(v$zone_id)
    if (cfg$engine %in% c("controlledburn","gridburn","cbr")) {
        if (nb != 1L || !identical(fields,"sum")) stop("unsupported in sparse sum adapter")
        return(list(ids=as.list(ids),columns=list(as.list(burn_sums(v,image,cfg$engine,cfg$cpus)))))
    }
    if (cfg$engine == "exactextractr") {
        # Use the built-in C++ summaries. Returning individual pixels to an
        # R closure is unnecessary and can be very expensive.
        if (identical(cfg$metrics_profile, "weighted")) {
            answer <- exact_extract(image, v, fields, weights = rast(cfg$weight), append_cols = "zone_id",
                                    force_df = TRUE, progress = FALSE)
            answer$weighted_mean[is.nan(answer$weighted_mean)] <- NA_real_
        } else {
            ops <- if (identical(cfg$metrics_profile, "shares")) "frac" else fields
            answer <- exact_extract(image, v, ops, append_cols = "zone_id", force_df = TRUE, progress = FALSE)
        }
        ids <- as.character(answer$zone_id)
        keys <- if (nb == 1) fields else unlist(lapply(seq_len(nb), function(i) paste0(fields, ".band_", i)))
        if (!all(keys %in% names(answer))) stop(paste("Unexpected fields", toString(names(answer))))
        return(list(ids=as.list(ids), columns=unname(lapply(keys, function(k) as.list(answer[[k]])))))
    }
    if ("median" %in% fields) stop("unsupported rank rule")
    if (identical(fields, "sum")) {
        if (cfg$engine == "terra-latest-weights-grid") {
            answer <- extract(image, v, fun = "sum", weights = TRUE, na.rm = TRUE, ID = TRUE)
        } else {
            answer <- extract(image, v, fun = "sum", exact = TRUE, na.rm = TRUE, ID = TRUE)
        }
        if (!identical(as.integer(answer$ID), seq_along(ids))) stop("Unexpected result IDs")
        cols <- lapply(seq_len(nb), function(i) {
            # A NaN sum denotes missing support for a completely external polygon.
            # Only the independent oracle may accept a missing sum as an empty sum.
            value <- answer[[i+1]]
            if (!is.numeric(value)) stop("Expected numeric sums")
            value[is.nan(value)] <- NA_real_
            as.list(value)
        })
    } else {
        # Terra cannot compute these five statistics together with an
        # exact coverage count in one built-in operation. Extract only once.
        df <- extract(image, v, exact = TRUE, ID = TRUE, raw = TRUE)
        df <- as.data.frame(df)
        if (is.null(df$fraction) || !all(df$ID %in% seq_along(ids))) stop("Unexpected extraction schema")
        by_id <- split(seq_len(nrow(df)), factor(df$ID, levels = seq_along(ids)))
        cols <- list()
        for (i in seq_len(nb)) {
            a <- df[[i + 1]]
            good <- is.finite(a) & is.finite(df$fraction) & df$fraction > 0
            aggregate_one <- function(index) {
                keep <- index[good[index]]
                x <- a[keep]
                m <- df$fraction[keep]
                total <- sum(x * m)
                support <- sum(m)
                c(sum=total, count=support, mean=if (support > 0) total / support else NA_real_,
                  min=if (length(x)) min(x) else NA_real_, max=if (length(x)) max(x) else NA_real_)
            }
            result <- do.call(rbind, lapply(by_id, aggregate_one))
            for (field in fields) cols[[length(cols)+1L]] <- as.list(unname(result[,field]))
        }
    }
    list(ids=as.list(ids), columns=cols)
}

run <- function() {
    if (!is.null(cfg$grid_files)) {
        start <- as.numeric(Sys.time())
        v <- read_zones()
        if (cfg$boundary == "bundle") {
            image <- rast(cfg$grid_files)
            names(image) <- paste0("band_", seq_along(cfg$grid_files))
            ans <- exact_extract(image, v, "sum", append_cols = "zone_id", force_df = TRUE, progress = FALSE)
            keys <- paste0("sum.band_", seq_along(cfg$grid_files))
            stopifnot(all(keys %in% names(ans)))
            return(list(ids=as.list(as.character(ans$zone_id)),
                        columns=unname(lapply(keys,function(k) as.list(ans[[k]])))))
        }
        columns <- times <- list()
        ids <- as.character(v$zone_id)
        for (i in seq_along(cfg$grid_files)) {
            ans <- compute(rast(cfg$grid_files[i]), v)
            stopifnot(identical(ans$ids,as.list(ids)))
            columns[[i]] <- ans$columns[[1]]
            times[[i]] <- 1000*(as.numeric(Sys.time())-start)
        }
        return(list(ids=as.list(ids),columns=columns,query_ms=times[-length(times)]))
    }
    if (cfg$boundary == "resident") return(compute(session, saved))
    image <- read_image()
    v <- if (prepare) saved else read_zones()
    if (!segment) return(compute(image, v))
    ids <- values <- times <- list()
    for (i in seq_len(nrow(v))) {
        tick <- as.numeric(Sys.time())
        row <- compute(image, v[i,])
        values[[i]] <- row$columns[[1]][[1]]
        ids[[i]] <- row$ids[[1]]
        times[[i]] <- 1000 * (as.numeric(Sys.time()) - tick)
    }
    list(ids=ids, columns=list(values), query_ms=times)
}
proc_io <- function() {
    if (!file.exists("/proc/self/io")) return(NULL)
    lines <- readLines("/proc/self/io", warn=FALSE)
    v <- as.numeric(sub(".*: ", "", lines))
    names(v) <- sub(":.*", "", lines)
    v
}
once <- function() {
    before <- proc_io()
    cpu <- proc.time()
    start <- as.numeric(Sys.time())
    tab <- run()
    elapsed <- (as.numeric(Sys.time()) - start) * 1000
    used <- proc.time() - cpu
    io <- proc_io() - before
    rss <- NA_real_
    if (file.exists("/proc/self/status")) {
        line <- grep("^VmHWM:", readLines("/proc/self/status", warn=FALSE), value=TRUE)
        if (length(line)) rss <- as.numeric(gsub("[^0-9]", "", line))/1024
    }
    for (column in tab$columns) {
        v <- unlist(column)
        if (any(is.nan(v)) || any(is.infinite(v))) stop("Nonfinite statistic")
    }
    open <- if (dir.exists("/proc/self/fd")) {
        targets <- Sys.readlink(list.files("/proc/self/fd", full.names=TRUE))
        sum(targets %in% c(cfg$zones, cfg$geojson, cfg$raster, cfg$weight, cfg$grid_files))
    } else NA_integer_
    list(ok=TRUE, open_inputs_after=open, table=list(ids=tab$ids, columns=tab$columns), query_ms=tab$query_ms,
         ms=elapsed, cpu_ms=1000 * sum(used[c("user.self","sys.self")]), rss_mib=rss,
         logical_read=unname(io["rchar"]), physical_read=unname(io["read_bytes"]))
}
input <- file("stdin", "r")
repeat {
    line <- readLines(input, n=1, warn=FALSE)
    if (length(line) == 0) break
    response <- tryCatch(once(), error=function(err) list(ok=FALSE, error=conditionMessage(err)))
    cat(toJSON(response, digits=I(17), auto_unbox=TRUE, na="null", null="null"), "\n", sep="")
    flush(stdout())
}
close(input)
