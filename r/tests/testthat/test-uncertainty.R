test_that("Given independent errors, when every linear wrapper runs, then values retain bits and variances match", {
  for (single in c(FALSE, TRUE)) {
    for (name in c("convolve", "correlate", "fftconvolve", "fftcorrelate", "oaconvolve", "oacorrelate", "circular_convolve", "circular_correlate")) {
      fun <- get(paste0("conv_", name))
      x <- c(1, 2, 3); k <- c(1, 2)
      args <- list(x = x, k = k, single = single)
      plain <- do.call(fun, args)
      result <- do.call(fun, c(args, list(std_dev = 0.125, std_dev_k = 0.25)))
      expect_identical(result$value, plain)
      circular <- startsWith(name, "circular")
      corr <- grepl("correlate", name)
      v <- double(length(plain))
      for (i in 0:2) for (j in 0:1) {
        dest <- i + if (corr) 1 - j else j
        if (circular) dest <- if (corr) (i - j + 3) %% 3 else dest %% 3
        v[dest + 1] <- v[dest + 1] + (0.125 * k[j + 1])^2 + (0.25 * x[i + 1])^2 + (0.125 * 0.25)^2
      }
      expect_equal(result$std_dev^2, v, tolerance = if (single) 1e-5 else 1e-12)
      zero <- do.call(fun, c(args, list(std_dev = 0)))
      expect_identical(zero$std_dev, double(length(plain)))
      for (bad in list(-1, Inf, NaN, c(0, 0))) {
        expect_error(do.call(fun, c(args, list(std_dev = bad))), "std_dev")
      }
    }
  }
})

test_that("Given repository fixtures, when zero-uncertainty variants replay them, then value bits agree", {
  dir <- Sys.getenv("RICEMATH_CONV_FIXTURES", test_path("..", "..", "..", "tests", "fixtures"))
  lines <- readLines(file.path(dir, "values.tsv"))
  rows <- read.delim(text = lines[!startsWith(lines, "#")], colClasses = "character", quote = "")
  names(rows)[1] <- "fn"
  values <- function(text) as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])
  supported <- c("convolve", "correlate", "fftconvolve", "fftcorrelate", "oaconvolve", "oacorrelate", "circular_convolve", "circular_correlate")
  rows <- rows[rows$kind == "r" & rows$error == "-" & rows$fn %in% supported, ]
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]; x <- values(row$x); k <- values(row$k)
    if (length(x) > 128 || any(!is.finite(c(x, k))) || any(abs(c(x, k)) > 1e100)) next
    f <- get(paste0("conv_", row$fn))
    args <- list(x = x, k = k)
    if (!startsWith(row$fn, "circular")) args$mode <- row$mode
    result <- do.call(f, c(args, list(std_dev = 0)))
    expect_identical(result$value, do.call(f, args))
    expect_identical(result$std_dev, double(length(result$value)))
  }
})

test_that("Given integer and volume samples, when new calls run, then outputs agree", {
  expect_identical(conv_convolve_exact(c("1", "-2"), c("3", "4")),
                   list(lo = c("3", "18446744073709551614", "18446744073709551608"), hi = c("0", "-1", "-1")))
  for (single in c(FALSE, TRUE)) {
    x <- c(1, 2, 3); k <- c(1, 2)
    expect_identical(conv_convolve_3d(x, c(1,1,3), k, c(1,1,2), single = single),
                     conv_convolve(x, k, single = single))
    got <- conv_convolve_3d(x, c(1,1,3), k, c(1,1,2), single = single, std_dev = 0.125)
    want <- conv_convolve(x, k, single = single, std_dev = 0.125)
    expect_identical(got, want[c("value", "std_dev")])
  }
})

test_that("Given inverse data, when uncertainty variants run, then value bits agree", {
  k <- exp(-(0:4 - 2)^2/2); k <- k / sum(k)
  signal <- as.double(0:63 >= 20 & 0:63 < 30) + 0.5 * sin(0.2 * 0:63)
  y <- vapply(0:63, function(i) sum(k * signal[(i + 64 - 0:4) %% 64 + 1]) + 0.02 * sin(2.9*i*i), double(1))
  for (single in c(FALSE, TRUE)) {
    for (name in c("wiener_deconvolve", "wiener_deconvolve_nsr", "tikhonov_gcv", "tikhonov_lcurve")) {
      f <- get(paste0("conv_", name)); args <- list(y = y, k = k, single = single)
      if (name == "wiener_deconvolve") args$snr <- 100
      if (name == "wiener_deconvolve_nsr") args$nsr <- rep(0.01, 64)
      if (name == "tikhonov_gcv") args$lambda <- 0.01
      plain <- do.call(f, args)
      got <- do.call(f, c(args, list(std_dev = 0.1)))
      expect_identical(got$value, if (name == "tikhonov_lcurve") plain$value else plain)
      expect_true(all(is.finite(got$std_dev) & got$std_dev >= 0))
    }
  }
})

test_that("Given shapes and lengths, when new helpers run, then buffer counts agree", {
  for (single in c(FALSE, TRUE)) {
    expect_identical(conv_output_len_3d(c(1,1,3), c(1,1,2), single = single), 4)
    expect_identical(conv_u3_work_len(c(1,1,3), c(1,1,2), single = single), 14)
    expect_identical(conv_u_work_len(3, 2, single = single), 14)
  }
  expect_gt(conv_exact_scratch_len(2, 2), 0)
})
