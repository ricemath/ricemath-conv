# Resampling and smoothing: replay the reference files of tests/data (read in place) at the
# tolerances of tests/resample.rs and tests/smoothing.rs, then one invalid input each.
data_dir <- Sys.getenv("RICEMATH_CONV_DATA", test_path("..", "..", "..", "tests", "data"))

table <- function(file) {
  lines <- readLines(file.path(data_dir, file))
  lines <- lines[!startsWith(lines, "#")]
  rows <- read.delim(text = lines, header = FALSE, colClasses = "character", quote = "", col.names = paste0("c", 1:10), fill = TRUE)
  rows
}
values <- function(text) if (text == "-") double() else as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])
whole <- function(text) as.numeric(text)
pick <- function(rows, fn) rows[rows$c1 == fn, , drop = FALSE]
close <- function(got, want, tol, what) {
  expect_length(got, length(want))
  expect_true(all(abs(got - want) <= tol), info = what)
}
edge_of <- function(name) match(name, c("reflect", "nearest", "constant", "periodic"), nomatch = 0L) - 1

res <- table("resample.tsv")
smo <- table("smoothing.tsv")

for (single in c(FALSE, TRUE)) {
  rel <- if (single) 1e-4 else 1
  test_that(paste("Given resample.tsv, when the length helpers run, then they equal the reference, single", single), {
    for (r in seq_len(nrow(pick(res, "upfirdn_len")))) {
      row <- pick(res, "upfirdn_len")[r, ]; p <- values(row$c5)
      expect_equal(conv_upfirdn_len(p[1], p[2], whole(row$c3), whole(row$c4), single), values(row$c8))
    }
    for (row in split(pick(res, "resample_poly_len"), seq_len(nrow(pick(res, "resample_poly_len"))))) {
      expect_equal(conv_resample_poly_len(whole(row$c5), whole(row$c3), whole(row$c4), single), values(row$c8))
    }
    for (row in split(pick(res, "kaiser_filter_len"), seq_len(nrow(pick(res, "kaiser_filter_len"))))) {
      expect_equal(conv_kaiser_filter_len(whole(row$c3), whole(row$c4), whole(row$c5), single), values(row$c8))
    }
  })

  test_that(paste("Given resample.tsv, when upfirdn and resample_poly run, then they equal the reference, single", single), {
    for (row in split(pick(res, "upfirdn"), seq_len(nrow(pick(res, "upfirdn"))))) {
      got <- conv_upfirdn(values(row$c6), values(row$c7), whole(row$c3), whole(row$c4), single)
      close(got, values(row$c8), if (single) 1e-5 * whole(row$c9) else 1e-15, row$c2)
    }
    for (row in split(pick(res, "upfirdn_u"), seq_len(nrow(pick(res, "upfirdn_u"))))) {
      got <- conv_upfirdn(values(row$c6), values(row$c7), whole(row$c3), whole(row$c4), single, std_dev = values(row$c5))
      close(got$std_dev, values(row$c8), if (single) 1e-5 else 1e-14, row$c2)
    }
    for (row in split(pick(res, "resample_poly"), seq_len(nrow(pick(res, "resample_poly"))))) {
      got <- conv_resample_poly(values(row$c6), whole(row$c3), whole(row$c4), values(row$c7), single)
      close(got, values(row$c8), (if (single) 1e-4 else 1e-13) * whole(row$c9), row$c2)
    }
    for (row in split(pick(res, "resample_poly_u"), seq_len(nrow(pick(res, "resample_poly_u"))))) {
      got <- conv_resample_poly(values(row$c6), whole(row$c3), whole(row$c4), values(row$c7), single, std_dev = values(row$c5))
      close(got$std_dev, values(row$c8), if (single) 1e-4 else 1e-13, row$c2)
    }
  })

  test_that(paste("Given resample.tsv, when Kaiser and Fourier functions run, then they equal the reference, single", single), {
    for (row in split(pick(res, "kaiser_lowpass"), seq_len(nrow(pick(res, "kaiser_lowpass"))))) {
      p <- values(row$c5)
      got <- conv_kaiser_lowpass(whole(row$c3), whole(row$c4), p[1], p[2], single)
      close(got, values(row$c8), if (single) 1e-5 else 1e-14, row$c2)
    }
    for (row in split(pick(res, "resample_poly_kaiser"), seq_len(nrow(pick(res, "resample_poly_kaiser"))))) {
      p <- values(row$c5)
      got <- conv_resample_poly_kaiser(values(row$c6), whole(row$c3), whole(row$c4), p[1], p[2], single)
      close(got, values(row$c8), (if (single) 1e-4 else 1e-13) * whole(row$c9), row$c2)
    }
    for (row in split(pick(res, "resample_fourier"), seq_len(nrow(pick(res, "resample_fourier"))))) {
      e <- values(row$c8)
      got <- conv_resample_fourier(values(row$c6), length(e), single)
      close(got, e, (if (single) 1e-4 else 1e-13) * max(whole(row$c9), 1), row$c2)
    }
    for (row in split(pick(res, "resample_fourier_u"), seq_len(nrow(pick(res, "resample_fourier_u"))))) {
      e <- values(row$c8)
      got <- conv_resample_fourier(values(row$c6), length(e), single, std_dev = values(row$c5))
      close(got$std_dev, e, if (single) 1e-4 else 1e-13, row$c2)
    }
  })

  test_that(paste("Given smoothing.tsv, when Savitzky-Golay functions run, then they equal the reference, single", single), {
    for (row in split(pick(smo, "savgol_coeffs"), seq_len(nrow(pick(smo, "savgol_coeffs"))))) {
      got <- conv_savgol_coeffs(whole(row$c3), whole(row$c4), whole(row$c5), as.numeric(row$c6), single)
      close(got, values(row$c10), if (single) 1e-5 else 1e-13, row$c2)
    }
    for (row in split(pick(smo, "savgol_coeffs_work_len"), seq_len(nrow(pick(smo, "savgol_coeffs_work_len"))))) {
      expect_equal(conv_savgol_coeffs_work_len(whole(row$c3), whole(row$c4), single), values(row$c10))
    }
    for (row in split(pick(smo, "savgol_filter_work_len"), seq_len(nrow(pick(smo, "savgol_filter_work_len"))))) {
      expect_equal(conv_savgol_filter_work_len(whole(row$c3), whole(row$c4), single), values(row$c10))
    }
    for (row in split(pick(smo, "savgol_filter"), seq_len(nrow(pick(smo, "savgol_filter"))))) {
      got <- conv_savgol_filter(values(row$c8), whole(row$c3), whole(row$c4), whole(row$c5),
                                as.numeric(row$c6), row$c7, 0, single)
      close(got, values(row$c10), if (single) 1e-4 else 1e-12, row$c2)
    }
    for (row in split(pick(smo, "savgol_filter_u"), seq_len(nrow(pick(smo, "savgol_filter_u"))))) {
      got <- conv_savgol_filter(values(row$c8), whole(row$c3), whole(row$c4), whole(row$c5),
                                as.numeric(row$c6), row$c7, 0, single, std_dev = values(row$c9))
      close(got$std_dev, values(row$c10), if (single) 1e-4 else 1e-13, row$c2)
    }
  })

  test_that(paste("Given smoothing.tsv, when Gaussian functions run, then they equal the reference, single", single), {
    for (row in split(pick(smo, "gaussian_kernel"), seq_len(nrow(pick(smo, "gaussian_kernel"))))) {
      got <- conv_gaussian_kernel(as.numeric(row$c3), whole(row$c4), as.numeric(row$c5), single)
      close(got, values(row$c10), if (single) 1e-5 else 1e-14, row$c2)
    }
    for (row in split(pick(smo, "gaussian_kernel_len"), seq_len(nrow(pick(smo, "gaussian_kernel_len"))))) {
      expect_equal(conv_gaussian_kernel_len(as.numeric(row$c3), as.numeric(row$c5), single), values(row$c10))
    }
    for (row in split(pick(smo, "gaussian_filter_1d"), seq_len(nrow(pick(smo, "gaussian_filter_1d"))))) {
      got <- conv_gaussian_filter_1d(values(row$c8), as.numeric(row$c3), whole(row$c4), as.numeric(row$c5), row$c7, 0, single)
      close(got, values(row$c10), if (single) 1e-4 else 1e-13, row$c2)
    }
    for (row in split(pick(smo, "gaussian_filter_1d_u"), seq_len(nrow(pick(smo, "gaussian_filter_1d_u"))))) {
      got <- conv_gaussian_filter_1d(values(row$c8), as.numeric(row$c3), whole(row$c4), as.numeric(row$c5), row$c7, 0, single, std_dev = values(row$c9))
      close(got$std_dev, values(row$c10), if (single) 1e-4 else 1e-13, row$c2)
    }
    nd <- rbind(pick(smo, "gaussian_filter_2d"), pick(smo, "gaussian_filter_3d"))
    expect_equal(nrow(nd), 6L)
    for (row in split(nd, seq_len(nrow(nd)))) {
      parts <- strsplit(row$c9, "|", fixed = TRUE)[[1]]
      shape <- values(parts[1]); x <- values(row$c8)
      dims <- length(shape)
      f <- get(paste0("conv_c_gaussian_filter_", dims, "d", if (single) "_f32" else ""))
      got <- f(x, shape, values(parts[2]), values(parts[3]), as.numeric(parts[4]), edge_of(row$c7), 0,
               double(32), double(length(x)), double(length(x)))$out
      close(got, values(row$c10), if (single) 1e-4 else 1e-13, row$c2)
    }
  })

  test_that(paste("Given invalid input, when a resampling or smoothing function runs, then it names the argument, single", single), {
    expect_error(conv_upfirdn(c(1, 2), c(1), 0, 1, single), "up")
    expect_error(conv_upfirdn(numeric(), c(1), 1, 1, single), "x")
    expect_error(conv_resample_poly_len(4, 1, 0, single), "down")
    expect_error(conv_kaiser_lowpass(1, 1, 4, -1, single))
    expect_error(conv_resample_fourier(c(1, 2, 3), 0, single))
    expect_error(conv_savgol_coeffs(4, 2, 0, 1, single), "window")
    expect_error(conv_savgol_filter(numeric(), 5, 2, single = single), "x")
    expect_error(conv_gaussian_kernel(-1, 0, 4, single), "sigma")
    expect_error(conv_gaussian_filter_1d(c(1, 2, 3), 1, 0, 4, "nowhere", 0, single), "edge")
    expect_error(conv_gaussian_filter(c(1, 2, 3), 1, single = single), "matrix")
    expect_error(conv_upfirdn("a", 1, 1, 1, single), "x")
    expect_error(conv_upfirdn(c(1, 2), 1, 1, 1, single, std_dev = -1), "std_dev")
    ok <- conv_gaussian_filter(matrix(rep(2, 12), 3), 1, truncate = 2, edge = "nearest", single = single)
    expect_equal(ok, matrix(2, 3, 4), tolerance = 1e-5)
  })
}

test_that("Given the page r/README.md, when its resampling and smoothing examples run, then each printed result equals the page", {
  page <- test_path("..", "..", "README.md")
  skip_if_not(file.exists(page))
  text <- paste(readLines(page), collapse = "\n")
  start <- regexpr("\n## Resampling and smoothing\n", text, fixed = TRUE)
  expect_true(start > 0)
  text <- substring(text, start)
  text <- sub("\n## Release notes\n.*$", "", text)
  show <- function(v) cat(signif(v, 6), "\n")
  blocks <- regmatches(text, gregexpr("(?s)```r\n((?:(?!```).)*?)\n```\n\nPrinted result:\n\n```text\n(.*?)\n```", text, perl = TRUE))[[1]]
  expect_equal(length(blocks), 22L)
  for (block in blocks) {
    code <- sub("(?s)^```r\n(.*?)\n```\n\nPrinted result:.*$", "\\1", block, perl = TRUE)
    want <- sub("(?s)^.*Printed result:\n\n```text\n(.*?)\n```$", "\\1", block, perl = TRUE)
    got <- paste(capture.output(eval(parse(text = code))), collapse = "\n")
    expect_identical(got, want, info = code)
  }
})
