# Functions with no fixture rows, and the error condition.
x <- c(3, -1, 4, 1, -5, 9, 2, 6)
k <- c(1, -2, 0.5)

wrap <- function(i, n) (i %% n) + 1

# Sums of the definition, one output at a time. sign is -1 to convolve, 1 to correlate.
grid_sums <- function(x, k, sign) {
  out <- x * 0
  for (i in seq_len(nrow(x))) {
    for (j in seq_len(ncol(x))) {
      for (a in seq_len(nrow(k))) {
        for (b in seq_len(ncol(k))) {
          out[i, j] <- out[i, j] + k[a, b] *
            x[wrap(i - 1 + sign * (a - 1), nrow(x)),
              wrap(j - 1 + sign * (b - 1), ncol(x))]
        }
      }
    }
  }
  out
}

for (single in c(FALSE, TRUE)) {
  tol <- if (single) 1e-5 else 1e-12

  test_that(paste("grid functions agree with the sums, single", single), {
    g <- matrix(as.double(1:12), nrow = 3)
    w <- matrix(c(1, -1, 2, 0.5), nrow = 2)
    expect_equal(conv_circular_convolve_2d(g, w, single),
                 grid_sums(g, w, -1), tolerance = tol)
    expect_equal(conv_circular_correlate_2d(g, w, single),
                 grid_sums(g, w, 1), tolerance = tol)
  })

  test_that(paste("batch and axis agree with one call each, single", single), {
    records <- list(a = x, b = x[1:5])
    g <- matrix(x, nrow = 2)
    for (mode in c("full", "same", "valid")) {
      expect_equal(conv_convolve_batch(records, k, mode, single),
                   lapply(records, conv_convolve, k, mode, single),
                   tolerance = tol)
      expect_equal(conv_correlate_batch(records, k, mode, single),
                   lapply(records, conv_correlate, k, mode, single),
                   tolerance = tol)
      expect_equal(conv_convolve_axis(g, k, 1, mode, single),
                   t(apply(g, 1, conv_convolve, k, mode, single)),
                   tolerance = tol)
      expect_equal(conv_correlate_axis(g, k, 1, mode, single),
                   t(apply(g, 1, conv_correlate, k, mode, single)),
                   tolerance = tol)
      expect_equal(conv_convolve_axis(t(g), k, 0, mode, single),
                   apply(t(g), 2, conv_convolve, k, mode, single),
                   tolerance = tol)
      expect_equal(conv_correlate_axis(t(g), k, 0, mode, single),
                   apply(t(g), 2, conv_correlate, k, mode, single),
                   tolerance = tol)
    }
  })

  test_that(paste("stream and recovery functions agree, single", single), {
    expect_equal(conv_direct_fir(x, k, single),
                 conv_convolve(x, k, "full", single), tolerance = tol)
    expect_equal(conv_wiener_deconvolve_nsr(x, k, rep(0.25, 8), single),
                 conv_wiener_deconvolve(x, k, 4, single), tolerance = tol)
    # With the kernel 1 the GCV score is the mean square of y.
    expect_equal(conv_tikhonov_gcv(x, 1, 0.5, single), mean(x^2),
                 tolerance = tol)
    # With the kernel 1 the estimate stays equal to y.
    expect_equal(conv_richardson_lucy(abs(x), 1, 3, single), abs(x),
                 tolerance = tol)
  })
}

test_that("rejected input gives a ricemath_error and R goes on", {
  g <- matrix(1, 2, 2)
  bad <- list(
    k = quote(conv_convolve(x, numeric(), "full")),
    x = quote(conv_convolve(numeric(), k)),
    x = quote(conv_convolve("a", k)),
    mode = quote(conv_convolve(x, k, "wide")),
    k = quote(conv_direct_fir(x, numeric())),
    lens = quote(conv_convolve_batch(list(), k)),
    axis = quote(conv_convolve_axis(g, 1, 2)),
    x = quote(conv_circular_convolve_2d(x, g)),
    k_rows = quote(conv_circular_convolve_2d(g, numeric() + g[0, ])),
    block = quote(conv_overlap_save(x, k, -1)),
    nsr = quote(conv_wiener_deconvolve_nsr(x, k, -1)),
    lambda = quote(conv_tikhonov_gcv(x, k, 0)),
    y = quote(conv_richardson_lucy(-x, k, 1)),
    iterations = quote(conv_richardson_lucy(abs(x), 1, 0)),
    method = quote(conv_method_cost("magic", 1, 1)),
    nx = quote(conv_fft_len(1.5, 1)),
    single = quote(conv_convolve(x, k, single = NA))
  )
  for (i in seq_along(bad)) {
    e <- tryCatch(eval(bad[[i]]), ricemath_error = function(e) e)
    expect_s3_class(e, "ricemath_error")
    expect_match(conditionMessage(e), "^ricemath: ")
  }
  expect_identical(conv_convolve(1, 2), 2)
})

test_that("the error names the input", {
  e <- tryCatch(conv_convolve(x, numeric()), ricemath_error = function(e) e)
  expect_identical(e$field, "k")
  expect_identical(conv_error_kind(e$code), 1L)
  expect_identical(conv_error_kind_name(e$code), e$kind)
  expect_match(conv_version(), "^[0-9]+\\.[0-9]+")
})
