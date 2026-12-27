# Custom inverse-CDF reductions over the libraries' planar cell fractions.
lower_ranks <- function(value, weight) {
    stopifnot(length(value) == length(weight))
    valid <- is.finite(value) & is.finite(weight) & weight > 0
    if (!any(valid)) return(rep(NA_real_, 4L))
    x <- value[valid]
    w <- weight[valid]
    order_x <- order(x, method = "radix")
    mass <- cumsum(w[order_x])
    targets <- c(.25, .5, .75, .95) * mass[length(mass)]
    x[order_x[findInterval(targets, mass, left.open = TRUE) + 1L]]
}

rank_table <- function(image, v) {
    ids <- as.character(v$zone_id)
    if (cfg$engine == "exactextractr") {
        by_id <- exact_extract(image, v, progress = FALSE)
        stopifnot(length(by_id) == length(ids))
        reduce <- function(df) {
            stopifnot(all(c("value", "coverage_fraction") %in% names(df)))
            lower_ranks(df$value, df$coverage_fraction)
        }
    } else {
        stopifnot(cfg$engine == "terra-latest-grid")
        df <- as.data.frame(extract(image, v, exact = TRUE, ID = TRUE, raw = TRUE))
        stopifnot(!is.null(df$fraction), all(df$ID %in% seq_along(ids)))
        by_id <- split(seq_len(nrow(df)), factor(df$ID, levels = seq_along(ids)))
        samples <- df[[2]]
        w <- df$fraction
        reduce <- function(k) lower_ranks(samples[k], w[k])
    }
    out <- vapply(by_id, reduce, numeric(4))
    columns <- lapply(1:4, function(k) as.list(unname(out[k, ])))
    list(ids = as.list(ids), columns = columns)
}
