#!/usr/bin/env Rscript
# All inputs are in memory. Coverage weights and summaries are built anew for each call.
suppressPackageStartupMessages({
    library(jsonlite)
    library(sf)
    library(terra)
    library(exactextractr)
})
cfg <- fromJSON(commandArgs(trailingOnly = TRUE)[1])
fields <- cfg$fields
engine <- cfg$engine
terraOptions(progress = 0)
zones <- st_read(cfg$zones, quiet = TRUE)
ids <- as.character(zones$zone_id)
image <- rast(cfg$raster)
values(image) <- values(image)
stopifnot(inMemory(image), nlyr(image) == cfg$bands)
names(image) <- paste0("band_", seq_len(cfg$bands))
if (engine == "terra-latest-grid") {
    stopifnot(as.character(packageVersion("terra")) == "1.9.67")
    zones <- vect(zones)
    crs(image) <- ""
    crs(zones) <- ""
}
if (engine == "stars-exact") {
    suppressPackageStartupMessages(library(stars))
    stopifnot(as.character(packageVersion("stars")) == "0.7.4")
    image <- st_as_stars(image)
    zones <- st_geometry(zones)
}
if (engine == "raster-exact") {
    suppressPackageStartupMessages(library(raster))
    stopifnot(as.character(packageVersion("raster")) == "3.6.32")
    image <- as(image, "Raster")
    zones <- as(zones,"Spatial")
    stopifnot(raster::inMemory(image))
}
emit_columns <- function(keys, columns) {
    list(ids = as.list(keys), columns = unname(lapply(columns, function(z) as.list(unname(z)))))
}
query <- function() {
    if (engine == "exactextractr") {
        answer <- exact_extract(image, zones, fields, append_cols = "zone_id", force_df = TRUE, progress = FALSE)
        keys <- if (cfg$bands == 1) fields else unlist(lapply(seq_len(cfg$bands), function(i) paste0(fields, ".band_", i)))
        stopifnot(all(keys %in% names(answer)))
        return(emit_columns(as.character(answer$zone_id), answer[keys]))
    }
    if (engine == "raster-exact") {
        cells <- raster::extract(image, zones, exact=TRUE, weights=TRUE, normalizeWeights=FALSE, small=FALSE)
        stopifnot(length(cells)==length(ids))
        totals <- vapply(cells, function(row) {
            if (is.null(row)) return(0)
            stopifnot(ncol(row)==2L)
            sum(row[,1]*row[,2], na.rm=TRUE)
        }, numeric(1))
        return(emit_columns(ids, list(totals)))
    }
    if (engine == "stars-exact") {
        answer <- aggregate(image, zones, sum, exact=TRUE, na.rm=TRUE)
        stopifnot(length(answer[[1]]) == length(ids), identical(st_geometry(answer),zones))
        return(emit_columns(ids,list(as.numeric(answer[[1]]))))
    }
    stopifnot(engine=="terra-latest-grid")
    if (identical(fields,"sum")) {
        answer <- terra::extract(image, zones, fun = "sum", exact = TRUE, na.rm = TRUE, ID = TRUE)
        stopifnot(identical(as.integer(answer$ID),seq_along(ids)))
        return(emit_columns(ids, answer[seq_len(cfg$bands)+1L]))
    }
    cells <- as.data.frame(terra::extract(image, zones, exact = TRUE, ID = TRUE, raw = TRUE))
    stopifnot(!is.null(cells$fraction), all(cells$ID %in% seq_along(ids)))
    by_id <- split(seq_len(nrow(cells)),factor(cells$ID,levels=seq_along(ids)))
    columns <- list()
    for (i in seq_len(cfg$bands)) {
        x <- cells[[i+1]]
        valid <- is.finite(x) & cells$fraction > 0
        summarize <- function(index) {
            keep <- index[valid[index]]
            values <- x[keep]
            weights <- cells$fraction[keep]
            total <- sum(values * weights)
            mass <- sum(weights)
            c(sum=total, count=mass, mean=if (mass>0) total/mass else NA_real_,
              min=if (length(keep)) min(values) else NA_real_, max=if (length(keep)) max(values) else NA_real_)
        }
        stats <- do.call(rbind,lapply(by_id,summarize))
        for (f in fields) columns[[length(columns)+1L]] <- stats[,f]
    }
    emit_columns(ids,columns)
}
io <- function() {
    lines <- readLines("/proc/self/io",warn=FALSE)
    setNames(as.numeric(sub(".*: ", "",lines)), sub(":.*","",lines))
}
rss <- function() {
    line <- grep("^VmHWM:", readLines("/proc/self/status",warn=FALSE),value=TRUE)
    as.numeric(gsub("[^0-9]", "",line))/1024
}
affinity <- function() {
    tasks <- list.files("/proc/self/task",full.names=TRUE)
    sets <- lapply(tasks,function(dir) {
        rows <- tryCatch(readLines(file.path(dir,"status"),warn=FALSE),error=function(e) character())
        line <- grep("^Cpus_allowed_list:",rows,value=TRUE)
        if (!length(line)) return(integer())
        parts <- strsplit(trimws(sub(".*:","",line)),",")[[1]]
        unlist(lapply(parts,function(part) {
            limits <- as.integer(strsplit(part,"-")[[1]])
            seq.int(limits[1],tail(limits,1))
        }))
    })
    as.list(sort(unique(unlist(sets))))
}
leaks <- function() {
    links <- Sys.readlink(list.files("/proc/self/fd", full.names=TRUE))
    sum(links %in% c(cfg$zones,cfg$raster))
}
stopifnot(leaks()==0)
initial <- rss()
run <- function() {
    before <- io()
    cpu <- proc.time()
    start <- as.numeric(Sys.time())
    tab <- query()
    elapsed <- (as.numeric(Sys.time())-start)*1000
    used <- proc.time()-cpu
    traffic <- io()-before
    list(ok=TRUE,table=tab,query_ms=list(),ms=elapsed,cpu_ms=1000*sum(used[c("user.self","sys.self")]),
         rss_mib=rss(),setup_rss_mib=initial,logical_read=unname(traffic["rchar"]),
         physical_read=unname(traffic["read_bytes"]),open_inputs_after=leaks(),
         assigned_cpus=as.list(cfg$assigned_cpus),observed_cpus=affinity())
}
input <- file("stdin","r")
repeat {
    line <- readLines(input,n=1,warn=FALSE)
    if (length(line)==0) break
    response <- tryCatch(run(),error=function(err) list(ok=FALSE,error=conditionMessage(err)))
    cat(toJSON(response,digits=I(17),auto_unbox=TRUE,na="null",null="null"),"\n",sep="")
    flush(stdout())
}
close(input)
