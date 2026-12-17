# Argument checks, buffer layout and the error condition.

modes <- c("full", "same", "valid")
methods <- c("direct", "fft", "overlap_add")

fail <- function(field, reason, code = NA_integer_, kind = "invalid input") {
  message <- sprintf("ricemath: %s: %s: %s", kind, field, reason)
  stop(structure(
    class = c("ricemath_error", "error", "condition"),
    list(message = message, call = NULL, code = code, kind = kind,
         field = field, reason = reason)
  ))
}

checked <- function(result) {
  if (is.list(result)) {
    fail(result$field, result$reason, result$code, result$kind)
  }
  result
}

samples <- function(v, name) {
  if (!is.null(v) && !is.numeric(v)) {
    fail(name, "must be a numeric vector")
  }
  as.double(v)
}

number <- function(v, name) {
  if (!is.numeric(v) || length(v) != 1L) {
    fail(name, "must be one number")
  }
  as.double(v)
}

# A length or a count: a whole number that a double holds exactly.
count <- function(v, name) {
  v <- number(v, name)
  if (!is.finite(v) || v < 0 || v != floor(v) || v > 2^52) {
    fail(name, "must be a whole number from 0 to 2^52")
  }
  v
}

flag <- function(v, name) {
  if (!isTRUE(v) && !isFALSE(v)) {
    fail(name, "must be TRUE or FALSE")
  }
  as.double(v)
}

# An unknown mode goes to the library as -1, and the library rejects it.
mode_code <- function(mode) match(mode, modes, nomatch = 0L) - 1

run <- function(op, single, x, k, p = 0, aux = double()) {
  flag(single, "single")
  checked(.Call(rmr_call, op, single, samples(x, "x"), samples(k, "k"),
                as.double(p), aux))
}

size <- function(op, single, ...) {
  flag(single, "single")
  p <- c(..., 0, 0, 0)
  checked(.Call(rmr_size, op, single, as.double(p)))
}

# The library reads grids row by row; R stores them column by column.
rows_first <- function(m, name) {
  if (!is.matrix(m)) {
    fail(name, "must be a matrix")
  }
  samples(as.vector(t(m)), name)
}

from_rows <- function(v, rows) matrix(v, nrow = rows, byrow = TRUE)

grid <- function(op, single, x, k) {
  out <- run(op, single, rows_first(x, "x"), rows_first(k, "k"),
             c(nrow(x), nrow(k)))
  from_rows(out, nrow(x))
}

batch <- function(op, single, x, k, mode) {
  if (!is.list(x)) {
    fail("x", "must be a list of numeric vectors")
  }
  lens <- as.double(lengths(x))
  code <- mode_code(mode)
  out <- run(op, single, unlist(x, use.names = FALSE), k, code, lens)
  sizes <- vapply(lens, function(n) {
    size(0L, single, n, length(k), code)
  }, double(1))
  ends <- cumsum(sizes)
  result <- Map(function(end, n) out[seq.int(end - n + 1, length.out = n)],
                ends, sizes)
  names(result) <- names(x)
  result
}

along <- function(op, single, x, k, axis, mode) {
  axis <- count(axis, "axis")
  data <- rows_first(x, "x")
  out <- run(op, single, data, k,
             c(mode_code(mode), nrow(x), ncol(x), axis))
  # axis 0 filters down each column, axis 1 along each row.
  rows <- if (axis == 0) length(out) / ncol(x) else nrow(x)
  from_rows(out, rows)
}
