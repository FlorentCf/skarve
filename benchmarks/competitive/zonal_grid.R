#!/usr/bin/env Rscript
# Fixed polygons and four inputs on the same grid. All geometry work is on the clock.
suppressPackageStartupMessages({
    library(jsonlite)
    library(sf)
    library(terra)
    library(zonal)
})
stopifnot(as.character(packageVersion("zonal")) == "0.1.1")
cfg <- fromJSON(commandArgs(trailingOnly = TRUE)[1])
stopifnot(cfg$engine == "zonal-r", length(cfg$grid_files)==4,
          cfg$boundary %in% c("bundle", "arrivals"))
data.table::setDTthreads(cfg$cpus)
collapse::set_collapse(nthreads=cfg$cpus)

run <- function(start) {
    v <- st_read(cfg$zones, quiet=TRUE)
    ids <- as.character(v$zone_id)
    paths <- cfg$grid_files
    batch <- cfg$boundary=="bundle"
    groups <- if (batch) list(paths) else as.list(paths)
    times <- columns <- missing <- list()
    w <- NULL
    for (i in seq_along(groups)) {
        x <- rast(groups[[i]])
        keys <- paste0("value_", seq_along(groups[[i]]))
        names(x) <- keys
        if (is.null(w)) w <- zonal::weight_grid(x, v, "zone_id", progress=FALSE)
        z <- zonal::zone_by_weights(x, w, "zone_id", fun="sum")
        idx <- match(ids, z$zone_id)
        stopifnot(!anyNA(idx), nrow(z)==length(ids), !anyDuplicated(idx), all(keys %in% names(z)))
        for (k in keys) {
            a <- z[[k]][idx]
            if (any(is.nan(a)) || any(is.infinite(a))) stop("Nonfinite sum")
            # Leave NA in the table. The ordinary gate accepts a missing sum
            # only where the independent reference records no valid support.
            columns[[length(columns)+1]] <- as.list(a)
            missing[[length(missing)+1]] <- sum(is.na(a))
        }
        times[[i]] <- 1000*(as.numeric(Sys.time())-start)
    }
    list(table=list(ids=as.list(ids),columns=columns), query_ms=times[-length(times)],
         missing=missing, rows=nrow(w))
}

io <- function() {
    raw <- readLines("/proc/self/io", warn=FALSE)
    setNames(as.numeric(sub(".*: ", "", raw)), sub(":.*", "", raw))
}

once <- function() {
    before <- io()
    cpu <- proc.time()
    start <- as.numeric(Sys.time())
    tab <- run(start)
    elapsed <- (as.numeric(Sys.time())-start)*1000
    used <- proc.time()-cpu
    counters <- io()-before
    peak <- grep("^VmHWM:",readLines("/proc/self/status", warn=FALSE),value=TRUE)
    targets <- Sys.readlink(list.files("/proc/self/fd",full.names=TRUE))
    list(ok=TRUE,table=tab$table,query_ms=tab$query_ms,missing_sums=tab$missing,coverage_rows=tab$rows,
         open_inputs_after=sum(targets %in% c(cfg$zones,cfg$grid_files)),
         ms=elapsed, cpu_ms=1000*sum(used[c("user.self","sys.self")]),
         rss_mib=as.numeric(gsub("[^0-9]","",peak))/1024,
         logical_read=unname(counters["rchar"]),physical_read=unname(counters["read_bytes"]))
}
input <- file("stdin","r")
repeat {
    line <- readLines(input, n=1, warn=FALSE)
    if (!length(line)) break
    answer <- tryCatch(once(),error=function(err) list(ok=FALSE,error=conditionMessage(err)))
    cat(toJSON(answer,digits=I(17),auto_unbox=TRUE,na="null",null="null"),"\n",sep="")
    flush(stdout())
}
close(input)
