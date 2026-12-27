# Inspect the actual R result before the timed worker checks finiteness.
# Stdin is closed, so sourcing defines the same reader and run() without a call.
script <- sub("^--file=", "", grep("^--file=", commandArgs(), value=TRUE))
source(file.path(dirname(script), "worker.R"))
raw <- run()
token <- function(v) {
    if (is.nan(v)) return("NaN")
    if (is.infinite(v)) return(if (v>0) "Infinity" else "-Infinity")
    v
}
raw$columns <- lapply(raw$columns, function(col) lapply(col, token))
cat(toJSON(raw, digits=I(17), auto_unbox=TRUE, na="null", null="null"), "\n")
