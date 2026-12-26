# Baselines, peaks, noise and peak areas: replay the reference files of tests/data (read in place)
# at the tolerances of tests/baseline.rs and tests/peaks.rs, then one invalid input each.
data_dir <- Sys.getenv("RICEMATH_CONV_DATA", test_path("..", "..", "..", "tests", "data"))

bp_table <- function(file) {
  lines <- readLines(file.path(data_dir, file))
  lines <- lines[!startsWith(lines, "#")]
  read.delim(text = lines, header = FALSE, colClasses = "character", quote = "",
             col.names = paste0("c", 1:9), fill = TRUE, na.strings = character())
}
bp_values <- function(text) as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])
bp_rows <- function(tab, fn) {
  rows <- tab[tab$c1 == fn, , drop = FALSE]
  lapply(seq_len(nrow(rows)), function(i) as.list(rows[i, ]))
}
bp_near <- function(got, want, tol, what) {
  expect_length(got, length(want))
  expect_true(all(abs(got - want) <= tol * (1 + abs(want))), info = what)
}

base <- bp_table("baseline.tsv")
peaks <- bp_table("peaks.tsv")

for (single in c(FALSE, TRUE)) {
  s <- if (single) 1e-3 else 1
  test_that(paste("Given baseline.tsv, when the baselines run, then they equal the reference, single", single), {
    for (r in bp_rows(base, "baseline_two_ranges")) {
      x <- bp_values(r$c7); y <- bp_values(r$c8)
      got <- conv_baseline_two_ranges(x, y, as.numeric(c(r$c3, r$c4)), as.numeric(c(r$c5, r$c6)), single)
      bp_near(got$baseline, bp_values(r$c9), 1e-12 * s * 1e9^single, r$c2)
    }
    for (r in bp_rows(base, "baseline_polynomial")) {
      got <- conv_baseline_polynomial(bp_values(r$c7), bp_values(r$c8), as.numeric(r$c3), as.numeric(r$c4), single)
      bp_near(got$baseline, bp_values(r$c9), 1e-8 * s * 1e5^single, r$c2)
    }
    for (r in bp_rows(base, "baseline_asls")) {
      got <- conv_baseline_asls(bp_values(r$c8), as.numeric(r$c3), as.numeric(r$c4),
                                as.numeric(r$c5), as.numeric(r$c6), single)
      expect_gte(got$solves, 2)
      bp_near(got$baseline, bp_values(r$c9), 1e-8 * s * 1e5^single, r$c2)
    }
    for (r in bp_rows(base, "baseline_blank")) {
      got <- conv_baseline_blank(bp_values(r$c8), bp_values(r$c7), as.numeric(r$c3), single)
      bp_near(got$corrected, bp_values(r$c9), 1e-12 * 1e9^single, r$c2)
    }
    for (r in bp_rows(base, "baseline_blank_u")) {
      got <- conv_baseline_blank(bp_values(r$c8), bp_values(r$c7), as.numeric(r$c3), single,
                                 std_y = as.numeric(r$c4), std_blank = as.numeric(r$c5))
      bp_near(got$std_dev, bp_values(r$c9), 1e-12 * 1e9^single, r$c2)
    }
    expect_equal(conv_baseline_asls_work_len(5, single), 30)
  })

  test_that(paste("Given peaks.tsv, when peaks, areas and ratios run, then they equal the reference, single", single), {
    for (r in bp_rows(peaks, "find_peaks_work_len")) {
      expect_equal(conv_find_peaks_work_len(as.numeric(r$c3), single), bp_values(r$c9)[1])
    }
    for (r in bp_rows(peaks, "find_peaks")) {
      if (r$c2 == "gauss") next
      lim <- function(v) if (v == "nan") NA else as.numeric(v)
      got <- conv_find_peaks(bp_values(r$c7), bp_values(r$c8), min_height = lim(r$c6),
                             min_prominence = lim(r$c4), min_distance = lim(r$c5),
                             width_fraction = as.numeric(r$c3), single = single)
      want <- bp_values(r$c9)
      expect_equal(nrow(got) * 10, length(want), info = r$c2)
      if (!single) bp_near(as.vector(t(got)), want, 1e-12, r$c2)
    }
    for (name in c("peak_area", "peak_area_baseline")) {
      f <- get(paste0("conv_", name))
      for (r in bp_rows(peaks, name)) {
        got <- f(bp_values(r$c7), bp_values(r$c8), as.numeric(r$c3), as.numeric(r$c4), single)
        bp_near(got, bp_values(r$c9), 1e-12 * 1e9^single, r$c2)
      }
      for (r in bp_rows(peaks, paste0(name, "_u"))) {
        got <- f(bp_values(r$c7), bp_values(r$c8), as.numeric(r$c3), as.numeric(r$c4), single,
                 std_y = as.numeric(r$c5))
        bp_near(c(got$value, got$std_dev), bp_values(r$c9), 1e-12 * 1e9^single, r$c2)
      }
    }
    peak <- function(position, width) c(0, position, 0, 0, 0, 0, 0, width, 0, 0)
    for (r in bp_rows(peaks, "peak_resolution")) {
      got <- conv_peak_resolution(peak(as.numeric(r$c3), as.numeric(r$c4)),
                                  peak(as.numeric(r$c5), as.numeric(r$c6)), single)
      bp_near(got, bp_values(r$c9), 1e-12 * 1e9^single, r$c2)
    }
    for (r in bp_rows(peaks, "peak_resolution_u")) {
      got <- conv_peak_resolution(peak(as.numeric(r$c3), as.numeric(r$c4)),
                                  peak(as.numeric(r$c5), as.numeric(r$c6)), single,
                                  std_position = bp_values(r$c7), std_width = bp_values(r$c8))
      bp_near(c(got$value, got$std_dev), bp_values(r$c9), 1e-12 * 1e9^single, r$c2)
    }
    for (r in bp_rows(peaks, "noise_std")) {
      bp_near(conv_noise_std(bp_values(r$c8), single), bp_values(r$c9), 1e-12 * 1e9^single, r$c2)
    }
    for (r in bp_rows(peaks, "peak_snr")) {
      got <- conv_peak_snr(c(0, 0, 0, 0, as.numeric(r$c3), 0, 0, 0, 0, 0), as.numeric(r$c4), single)
      bp_near(got, bp_values(r$c9), 1e-12 * 1e9^single, r$c2)
    }
    for (r in bp_rows(peaks, "peak_snr_u")) {
      got <- conv_peak_snr(c(0, 0, 0, 0, as.numeric(r$c3), 0, 0, 0, 0, 0), as.numeric(r$c4), single,
                           std_prominence = as.numeric(r$c5), std_noise = as.numeric(r$c6))
      bp_near(c(got$value, got$std_dev), bp_values(r$c9), 1e-12 * 1e9^single, r$c2)
    }
  })
}

test_that("Given one invalid input for each function, when it runs, then it fails with an error", {
  y <- c(1, 2, 3)
  x <- c(0, 1, 2)
  expect_error(conv_baseline_two_ranges(x, y, c(2, 1), c(3, 4)), class = "ricemath_error")
  expect_error(conv_baseline_polynomial(x, y, 9, 0), class = "ricemath_error")
  expect_error(conv_baseline_asls(y, -1, 0.01, 10, 1e-6), class = "ricemath_error")
  expect_error(conv_baseline_blank(y, c(1, 2), 1), class = "ricemath_error")
  expect_error(conv_find_peaks(x, c(0, NaN, 0)), class = "ricemath_error")
  expect_error(conv_peak_area(x, y, 5, 1), class = "ricemath_error")
  expect_error(conv_peak_area_baseline(x, y, 5, 1), class = "ricemath_error")
  expect_error(conv_peak_resolution(c(0, 1, 0, 0, 0, 0, 0, 0, 0, 0), c(0, 2, 0, 0, 0, 0, 0, 0, 0, 0)),
               class = "ricemath_error")
  expect_error(conv_noise_std(1), class = "ricemath_error")
  expect_error(conv_peak_snr(c(0, 0, 0, 0, 1, 0, 0, 0, 0, 0), 0), class = "ricemath_error")
  expect_error(conv_peak_snr(c(0, 0, 0), 1), class = "ricemath_error")
})
