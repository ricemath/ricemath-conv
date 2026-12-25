# Resampling and smoothing. Each function calls the C library; single = TRUE
# calls the 32-bit (f32) function of the same name. A function with std_dev
# returns list(value, std_dev) and propagates independent standard
# uncertainties in sample units.

edges <- c("reflect", "nearest", "constant", "periodic", "polynomial")

# An unknown edge goes to the library as -1, and the library rejects it.
edge_code <- function(edge) match(edge, edges, nomatch = 0L) - 1

native <- function(name, single, ...) {
  flag(single, "single")
  get(paste0("conv_c_", name, if (single) "_f32" else ""))(...)
}

# A scalar std_dev holds for every sample.
spread <- function(std_dev, n) {
  std_dev <- samples(std_dev, "std_dev")
  if (length(std_dev) == 1L) rep(std_dev, n) else std_dev
}

conv_upfirdn_len <- function(nx, nh, up, down, single = FALSE) {
  native("upfirdn_len", single, count(nx, "nx"), count(nh, "nh"), count(up, "up"), count(down, "down"))$out
}

conv_resample_poly_len <- function(nx, up, down, single = FALSE) {
  native("resample_poly_len", single, count(nx, "nx"), count(up, "up"), count(down, "down"))$out
}

conv_kaiser_filter_len <- function(up, down, half_width, single = FALSE) {
  native("kaiser_filter_len", single, count(up, "up"), count(down, "down"), count(half_width, "half_width"))$out
}

conv_savgol_coeffs_work_len <- function(window, degree, single = FALSE) {
  native("savgol_coeffs_work_len", single, count(window, "window"), count(degree, "degree"))$out
}

conv_savgol_filter_work_len <- function(window, degree, single = FALSE) {
  native("savgol_filter_work_len", single, count(window, "window"), count(degree, "degree"))$out
}

conv_gaussian_kernel_len <- function(sigma, truncate = 4, single = FALSE) {
  native("gaussian_kernel_len", single, number(sigma, "sigma"), number(truncate, "truncate"))$out
}

conv_upfirdn <- function(x, h, up = 1, down = 1, single = FALSE, std_dev = NULL) {
  x <- samples(x, "x"); h <- samples(h, "h")
  n <- conv_upfirdn_len(length(x), length(h), up, down, single)
  if (is.null(std_dev)) {
    return(native("upfirdn", single, x, h, count(up, "up"), count(down, "down"), double(n))$out)
  }
  r <- native("upfirdn_u", single, x, h, count(up, "up"), count(down, "down"),
              spread(std_dev, length(x)), double(n), double(n))
  list(value = r$out, std_dev = r$out_std)
}

conv_kaiser_lowpass <- function(up, down, half_width, beta, single = FALSE) {
  n <- conv_kaiser_filter_len(up, down, half_width, single)
  native("kaiser_lowpass", single, count(up, "up"), count(down, "down"),
         count(half_width, "half_width"), number(beta, "beta"), double(n))$h
}

conv_resample_poly <- function(x, up, down, h, single = FALSE, std_dev = NULL) {
  x <- samples(x, "x"); h <- samples(h, "h")
  n <- conv_resample_poly_len(length(x), up, down, single)
  if (is.null(std_dev)) {
    return(native("resample_poly", single, x, count(up, "up"), count(down, "down"), h, double(n))$out)
  }
  r <- native("resample_poly_u", single, x, count(up, "up"), count(down, "down"), h,
              spread(std_dev, length(x)), double(n), double(n))
  list(value = r$out, std_dev = r$out_std)
}

conv_resample_poly_kaiser <- function(x, up, down, half_width = 8, beta = 8.6, single = FALSE) {
  x <- samples(x, "x")
  n <- conv_resample_poly_len(length(x), up, down, single)
  f <- conv_kaiser_filter_len(up, down, half_width, single)
  native("resample_poly_kaiser", single, x, count(up, "up"), count(down, "down"),
         count(half_width, "half_width"), number(beta, "beta"), double(n), double(f))$out
}

conv_resample_fourier <- function(x, n_out, single = FALSE, std_dev = NULL) {
  x <- samples(x, "x"); n_out <- count(n_out, "n_out")
  if (is.null(std_dev)) return(native("resample_fourier", single, x, double(n_out))$out)
  r <- native("resample_fourier_u", single, x, spread(std_dev, length(x)), double(n_out), double(n_out))
  list(value = r$out, std_dev = r$out_std)
}

conv_savgol_coeffs <- function(window, degree, deriv = 0, delta = 1, single = FALSE) {
  w <- conv_savgol_coeffs_work_len(window, degree, single)
  native("savgol_coeffs", single, count(window, "window"), count(degree, "degree"),
         count(deriv, "deriv"), number(delta, "delta"), double(window), double(w))$coeffs
}

conv_savgol_filter <- function(x, window, degree, deriv = 0, delta = 1, edge = "reflect",
                               cval = 0, single = FALSE, std_dev = NULL) {
  x <- samples(x, "x")
  w <- double(conv_savgol_filter_work_len(window, degree, single) + 2 * length(x))
  args <- list(x, count(window, "window"), count(degree, "degree"), count(deriv, "deriv"),
               number(delta, "delta"), edge_code(edge), number(cval, "cval"))
  if (is.null(std_dev)) {
    return(do.call(native, c(list("savgol_filter", single), args, list(double(length(x)), w)))$out)
  }
  r <- do.call(native, c(list("savgol_filter_u", single), args,
                         list(spread(std_dev, length(x)), double(length(x)), double(length(x)), w)))
  list(value = r$out, std_dev = r$out_std)
}

conv_gaussian_kernel <- function(sigma, order = 0, truncate = 4, single = FALSE) {
  n <- conv_gaussian_kernel_len(sigma, truncate, single)
  native("gaussian_kernel", single, number(sigma, "sigma"), count(order, "order"),
         number(truncate, "truncate"), double(n))$kernel
}

conv_gaussian_filter_1d <- function(x, sigma, order = 0, truncate = 4, edge = "reflect",
                                    cval = 0, single = FALSE, std_dev = NULL) {
  x <- samples(x, "x")
  k <- double(conv_gaussian_kernel_len(sigma, truncate, single))
  args <- list(x, number(sigma, "sigma"), count(order, "order"), number(truncate, "truncate"),
               edge_code(edge), number(cval, "cval"))
  if (is.null(std_dev)) {
    return(do.call(native, c(list("gaussian_filter_1d", single), args, list(k, double(length(x)))))$out)
  }
  r <- do.call(native, c(list("gaussian_filter_1d_u", single), args,
                         list(spread(std_dev, length(x)), k, double(length(x)), double(length(x)))))
  list(value = r$out, std_dev = r$out_std)
}

# A matrix (2 axes) or a 3-d array. The library reads it row by row, last axis fastest.
conv_gaussian_filter <- function(x, sigma, order = NULL, truncate = 4, edge = "reflect",
                                 cval = 0, single = FALSE) {
  shape <- dim(x)
  if (length(shape) != 2L && length(shape) != 3L) fail("x", "must be a matrix or a 3-d array")
  d <- length(shape)
  sigma <- samples(sigma, "sigma")
  if (length(sigma) == 1L) sigma <- rep(sigma, d)
  order <- if (is.null(order)) rep(0, d) else as.double(order)
  if (length(sigma) != d || length(order) != d) fail("sigma", "needs one value per axis")
  flat <- samples(if (d == 2L) as.vector(t(x)) else as.vector(aperm(x, 3:1)), "x")
  k <- double(max(vapply(sigma, function(s) {
    n <- tryCatch(conv_gaussian_kernel_len(s, truncate, single), error = function(e) 1)
    n
  }, double(1))))
  n <- length(flat)
  r <- native(paste0("gaussian_filter_", d, "d"), single, flat, as.double(shape), sigma, order,
              number(truncate, "truncate"), edge_code(edge), number(cval, "cval"),
              k, double(n), double(n))
  if (d == 2L) matrix(r$out, nrow = shape[1], byrow = TRUE) else aperm(array(r$out, rev(shape)), 3:1)
}
