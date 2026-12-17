# Replay of the repository fixtures (tests/fixtures/, made by tools/oracle).
fixtures <- function(name) {
  dir <- Sys.getenv("RICEMATH_CONV_FIXTURES",
                    test_path("..", "..", "..", "tests", "fixtures"))
  lines <- readLines(file.path(dir, name))
  rows <- read.delim(text = lines[!startsWith(lines, "#")],
                     colClasses = "character", quote = "")
  names(rows)[1] <- "fn"
  rows
}

values <- function(text) {
  if (text %in% c("empty", "-")) {
    return(double())
  }
  as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])
}

call_row <- function(row, single) {
  f <- get(paste0("conv_", row$fn))
  x <- values(row$x)
  k <- values(row$k)
  switch(row$fn,
    circular_convolve = ,
    circular_correlate = f(x, k, single = single),
    overlap_save = ,
    wiener_deconvolve = f(x, k, as.numeric(row$param), single = single),
    f(x, k, if (row$mode == "-") "full" else row$mode, single = single))
}

# The bound of the row against route O, as the fixture header states it.
within_bound <- function(got, row, eps, tiny) {
  want <- values(row$o)
  if (length(got) != length(want)) {
    return(FALSE)
  }
  rule <- strsplit(row$tol, ":", fixed = TRUE)[[1]]
  factor <- as.numeric(rule[2])
  scale <- values(row$scale)
  finite <- is.finite(want)
  same_class <- all(is.nan(got[is.nan(want)])) &&
    identical(got[is.infinite(want)], want[is.infinite(want)])
  diff <- got[finite] - want[finite]
  close <- if (rule[1] == "elem") {
    all(abs(diff) <= factor * (eps * scale[finite] + tiny))
  } else {
    # Scale by the largest difference so that the squares do not overflow.
    top <- max(abs(diff), 0)
    norm <- if (top == 0) 0 else top * sqrt(sum((diff / top)^2))
    norm <= factor * (eps * scale[1] + tiny)
  }
  same_class && isTRUE(close)
}

replay <- function(file, single, eps, tiny) {
  rows <- fixtures(file)
  # The wrappers size the output themselves, so short-output rows do not apply.
  rows <- rows[rows$kind == "r" & rows$error != "InvalidInput:out", ]
  bad <- character()
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    got <- tryCatch(call_row(row, single), ricemath_error = function(e) e)
    ok <- if (row$error == "-") {
      is.numeric(got) && within_bound(got, row, eps, tiny)
    } else {
      inherits(got, "ricemath_error") &&
        identical(paste0("InvalidInput:", got$field), row$error)
    }
    if (!ok) {
      bad <- c(bad, paste(row$fn, row$case, row$mode))
    }
  }
  expect_gt(nrow(rows), 500)
  expect_identical(bad, character())
}

test_that("f64 fixture rows agree", {
  replay("values.tsv", FALSE, 2^-52, 2^-1022)
})

test_that("f32 fixture rows agree", {
  replay("values_f32.tsv", TRUE, 2^-23, 2^-126)
})

call_exact <- function(fn, a, single) {
  n <- function(j) as.numeric(a[j])
  switch(fn,
    output_len = conv_output_len(n(1), n(2), a[3], single),
    wiener_scratch_len = conv_wiener_scratch_len(n(1), single),
    method_cost = conv_method_cost(a[1], n(2), n(3), n(4) == 1, single),
    choose_method = conv_choose_method(n(1), n(2), n(3) == 1, n(4) == 1,
                                       single),
    get(paste0("conv_", fn))(n(1), n(2), single))
}

test_that("exact fixture rows agree", {
  rows <- fixtures("exact.tsv")
  # Numbers past 2^52 are not exact in R, and the wrappers reject them.
  big <- vapply(strsplit(paste(rows$args, rows$value, sep = ","), ","),
                function(a) {
                  any(suppressWarnings(as.numeric(a)) > 2^52, na.rm = TRUE)
                }, logical(1))
  rows <- rows[!big, ]
  plain <- function(text) gsub("[-_]", "", text)
  bad <- character()
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    a <- strsplit(row$args, ",", fixed = TRUE)[[1]]
    if (row$fn == "method_cost") {
      a[1] <- sub("-", "_", a[1])
    }
    for (single in c(FALSE, TRUE)) {
      got <- tryCatch(
        call_exact(row$fn, a, single),
        ricemath_error = function(e) paste0("InvalidInput:", e$field))
      want <- if (row$error != "-") row$error else row$value
      same <- if (is.numeric(got)) {
        isTRUE(got == suppressWarnings(as.numeric(want)))
      } else {
        identical(plain(got), plain(want))
      }
      if (!same) {
        bad <- c(bad, paste(row$fn, row$args, want, format(got)))
      }
    }
  }
  expect_gt(nrow(rows), 20)
  expect_identical(bad, character())
})
