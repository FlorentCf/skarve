# Each library yields sparse coverage. Add a single raster window read and
# aggregate with differences of prefix sums for runs plus explicit edge terms.
burn_sums <- function(v, image, engine="controlledburn", threads=1L) {
    if (engine=="cbr") {
        t <- cbr::cb_burn(sf::st_geometry(v), extent=as.vector(terra::ext(image)),
                          dimension=c(ncol(image), nrow(image)), coverage=TRUE, threads=threads)
        if (nrow(t$notes)) stop("Unexpected geometry processing notes")
    } else if (engine=="gridburn") {
        t <- gridburn::burn_sparse(sf::st_geometry(v), extent=as.vector(terra::ext(image)),
                                   dimension=c(ncol(image),nrow(image)))
        t$edges$fraction <- t$edges$weight
    } else {
        t <- controlledburn::burn(sf::st_geometry(v), extent=as.vector(terra::ext(image)),
                                  dimension=c(ncol(image), nrow(image)), mode="coverage")
    }
    out <- numeric(nrow(v))
    r <- t$runs
    e <- t$edges
    if (!nrow(r) && !nrow(e)) return(out)
    # The tables use one-based (row, column), row 1 is the north side.
    top <- min(r$row, e$row)
    bottom <- max(r$row, e$row)
    left <- min(r$col_start, e$col)
    right <- max(r$col_end, e$col)
    width <- right-left+1L
    if (top < 1L || bottom > nrow(image) || left < 1L || right > ncol(image)) stop("Invalid sparse window")
    terra::readStart(image)
    on.exit(terra::readStop(image))
    x <- terra::readValues(image, row=top, nrows=bottom-top+1L, col=left, ncols=width, mat=FALSE)
    if (length(x) != width*(bottom-top+1L)) stop("Short raster read")
    x[is.na(x)] <- 0
    by_id <- function(out, terms, id) {
        sums <- rowsum(terms, id, reorder=FALSE)
        keys <- as.integer(rownames(sums))
        if (anyNA(keys) || any(keys < 1L | keys > length(out))) stop("Invalid feature ID")
        out[keys] <- out[keys] + sums[,1L]
        out
    }
    if (nrow(r)) {
        prefix <- c(0, cumsum(x))
        base <- (r$row - top)*width - left + 1L
        out <- by_id(out, prefix[base+r$col_end+1L] - prefix[base+r$col_start], r$id)
    }
    if (nrow(e)) {
        i <- (e$row - top)*width + e$col-left+1L
        out <- by_id(out, x[i]*e$fraction, e$id)
    }
    out
}
