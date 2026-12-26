# Baselines, peaks, noise and peak areas. Each function calls the C library; single = TRUE calls
# the 32-bit (f32) function of the same name. A peak is a numeric vector of ten values named
# peak_columns (one row of the matrix that conv_find_peaks returns). A function with a standard
# uncertainty argument returns list(value, std_dev) and treats the errors as independent.

peak_columns <- c("index", "position", "height", "fit_height", "prominence", "left_base",
                  "right_base", "width", "left_x", "right_x")

peak_vector <- function(peak, name) {
  if (!is.numeric(peak) || length(peak) != 10L) {
    fail(name, "must be a numeric vector of 10 peak values")
  }
  as.double(peak)
}

# NA means no limit; the library reads a value that is not finite as no limit.
`%or%` <- function(a, b) if (is.null(a)) b else a

limit <- function(v, name) {
  if (length(v) == 1L && is.na(v)) return(NaN)
  number(v, name)
}

conv_baseline_asls_work_len <- function(n, single = FALSE) {
  native("baseline_asls_work_len", single, count(n, "n"))$out
}

conv_baseline_two_ranges <- function(x, y, left, right, single = FALSE) {
  n <- length(x)
  r <- native("baseline_two_ranges", single, samples(x, "x"), samples(y, "y"),
              samples(left, "left"), samples(right, "right"), double(n), double(n))
  list(baseline = r$baseline, corrected = r$corrected)
}

conv_baseline_polynomial <- function(x, y, degree, clips = 0, single = FALSE) {
  n <- length(x)
  r <- native("baseline_polynomial", single, samples(x, "x"), samples(y, "y"),
              count(degree, "degree"), count(clips, "clips"), double(n), double(n))
  list(baseline = r$baseline, corrected = r$corrected)
}

conv_baseline_asls <- function(y, lambda, p, max_iter = 100, tol = 1e-6, single = FALSE) {
  n <- length(y)
  work <- double(conv_baseline_asls_work_len(n, single))
  r <- native("baseline_asls", single, samples(y, "y"), number(lambda, "lambda"),
              number(p, "p"), count(max_iter, "max_iter"), number(tol, "tol"),
              double(n), double(n), work)
  list(baseline = r$baseline, corrected = r$corrected, solves = r$written)
}

conv_baseline_blank <- function(y, blank, scale, single = FALSE, std_y = NULL, std_blank = NULL) {
  n <- length(y)
  if (is.null(std_y) && is.null(std_blank)) {
    r <- native("baseline_blank", single, samples(y, "y"), samples(blank, "blank"),
                number(scale, "scale"), double(n), double(n))
    return(list(baseline = r$baseline, corrected = r$corrected))
  }
  r <- native("baseline_blank_u", single, samples(y, "y"), samples(blank, "blank"),
              number(scale, "scale"), spread(std_y %or% 0, n),
              spread(std_blank %or% 0, length(blank)), double(n), double(n), double(n))
  list(baseline = r$baseline, corrected = r$corrected, std_dev = r$out_std)
}

conv_find_peaks_work_len <- function(n, single = FALSE) {
  native("find_peaks_work_len", single, count(n, "n"))$out
}

# Returns a matrix with one row for each peak and the columns of peak_columns.
conv_find_peaks <- function(x, y, min_height = NA, min_prominence = NA, min_distance = NA,
                            min_width = NA, width_fraction = 0.5, single = FALSE) {
  limits <- c(limit(min_height, "min_height"), limit(min_prominence, "min_prominence"),
              limit(min_distance, "min_distance"), limit(min_width, "min_width"),
              number(width_fraction, "width_fraction"))
  n <- length(x)
  r <- native("find_peaks", single, samples(x, "x"), samples(y, "y"), limits, double(512),
              double(conv_find_peaks_work_len(n, single)))
  matrix(r$peaks, ncol = 10L, byrow = TRUE, dimnames = list(NULL, peak_columns))
}

area <- function(name, x, y, lo, hi, single, std_y) {
  x <- samples(x, "x")
  y <- samples(y, "y")
  lo <- number(lo, "lo")
  hi <- number(hi, "hi")
  if (is.null(std_y)) return(native(name, single, x, y, lo, hi)$value)
  r <- native(paste0(name, "_u"), single, x, y, spread(std_y, length(y)), lo, hi)
  list(value = r$value, std_dev = r$out_std)
}

conv_peak_area <- function(x, y, lo, hi, single = FALSE, std_y = NULL) {
  area("peak_area", x, y, lo, hi, single, std_y)
}

conv_peak_area_baseline <- function(x, y, lo, hi, single = FALSE, std_y = NULL) {
  area("peak_area_baseline", x, y, lo, hi, single, std_y)
}

conv_peak_resolution <- function(a, b, single = FALSE, std_position = NULL, std_width = NULL) {
  a <- peak_vector(a, "a")
  b <- peak_vector(b, "b")
  if (is.null(std_position) && is.null(std_width)) {
    return(native("peak_resolution", single, a, b)$value)
  }
  r <- native("peak_resolution_u", single, a, b, samples(std_position %or% c(0, 0), "std_position"),
              samples(std_width %or% c(0, 0), "std_width"))
  list(value = r$value, std_dev = r$out_std)
}

conv_noise_std <- function(y, single = FALSE) {
  native("noise_std", single, samples(y, "y"))$value
}

conv_peak_snr <- function(peak, noise, single = FALSE, std_prominence = NULL, std_noise = NULL) {
  peak <- peak_vector(peak, "peak")
  noise <- number(noise, "noise")
  if (is.null(std_prominence) && is.null(std_noise)) {
    return(native("peak_snr", single, peak, noise)$value)
  }
  r <- native("peak_snr_u", single, peak, noise, number(std_prominence %or% 0, "std_prominence"),
              number(std_noise %or% 0, "std_noise"))
  list(value = r$value, std_dev = r$out_std)
}
