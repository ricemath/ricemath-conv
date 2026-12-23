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
