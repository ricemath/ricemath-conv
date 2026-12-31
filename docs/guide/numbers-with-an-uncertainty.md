# Numbers with an uncertainty

A plain call takes your numbers and gives the result. This page shows the call that also tells you how far to trust the result. Every function that has this call ends with `_u`.

Here is a plain call, a moving average of two neighbours (`convolve` with the weights `0.5, 0.5`):

    convolve(x, k, Mode::Valid, out)   // out = the averages, nothing else

## Without uncertainty nothing changes

The plain functions (`convolve`, `correlate`, `fftconvolve` and the others) keep their signature and their result. The `_u` functions are new names beside them. They do not change a plain call, and the value they return has the same bits as the plain function.

## What this library has

This library has the form with one standard deviation for each input. The `_u` function takes a `StdDevs` with two slices:

- `std_dev`: the standard deviation of the signal `x`, in the unit of `x`. Give one value for all samples (a slice of length 1) or one value for each sample.
- `std_dev_k`: the same for the kernel `k`.

`std_dev` is the typical size of the error of a measured number: about two readings in three lie within one `std_dev` of the true value. A `std_dev` of 0 means the number is exact. Each value must be finite and not negative.

Use the `_u` call when your readings come with a known error, for example from an instrument sheet, and you want the error of the smoothed result. The errors of two samples are taken as independent of each other.

The functions that take it are `convolve_u`, `correlate_u`, `fftconvolve_u`, `fftcorrelate_u`, `oaconvolve_u`, `oacorrelate_u`, `circular_convolve_u`, `circular_correlate_u`, `wiener_deconvolve_u`, `wiener_deconvolve_nsr_u` and `tikhonov_gcv_u` in `ricemath_conv::uncertainty`. They write the value and its standard uncertainty into two buffers, and use a `work` buffer whose size `u_work_len` gives. Other language pages (for example [Python](../python.md) and [C](../c-api.md)) list their `_u` forms.

## Example: four temperature readings

Four readings, each known to 0.5 degrees. The kernel (the weights) is exact. Plain and uncertain call side by side:

```rust
let x = [20.0_f64, 22.0, 21.0, 25.0];
let k = [0.5, 0.5];
let mut plain = [0.0; 3];
convolve(&x, &k, Mode::Valid, &mut plain).unwrap();
let _ = writeln!(printed, "plain: {plain:?}");

let std_dev = [0.5]; // one standard deviation for all readings
let std_dev_k = [0.0]; // the weights are exact
let mut out = [0.0; 3];
let mut out_std = [0.0; 3];
let mut work = [0.0; 16];
let need = u_work_len(x.len(), k.len(), Mode::Valid).unwrap();
let sd = StdDevs {
    std_dev: &std_dev,
    std_dev_k: &std_dev_k,
};
convolve_u(
    &x,
    &k,
    sd,
    Mode::Valid,
    &mut out,
    &mut out_std,
    &mut work[..need],
)
.unwrap();
let _ = writeln!(printed, "value: {out:?}");
let _ = writeln!(printed, "std:   {out_std:?}");
```

The test `tests/guide_uncertainty.rs` runs this code in the gate and compares what it prints with this text. The example uses `printed` and `writeln!` in place of `println!`:

```text
plain: [21.0, 21.5, 23.0]
value: [21.0, 21.5, 23.0]
std:   [0.3535533905932738, 0.3535533905932738, 0.3535533905932738]
```

The values are the same in both calls. Each average of two readings with error 0.5 has error 0.5 × √(0.25 + 0.25) ≈ 0.354, smaller than 0.5.

## Bad input and results that are not available

There is no warning channel: a `_u` function returns `Err` when an input cannot be used. The error names the parameter: `std_dev` or `std_dev_k` with the wrong length (not 1 and not the sample count) or with a value that is negative or not finite; `out_std` or `work` too short. Nothing is written as a guess.

`richardson_lucy` has no `_u` form, because it is not linear and has no simple rule. To estimate its uncertainty, run it many times on copies of `y` with noise of the size `std_dev` and a fixed seed, and take the standard deviation of the outputs.

## Inputs that depend on each other, and the method

The method treats the errors of two samples as independent. When your readings share an error (the same drift, the same offset), the number is too small. The sums are exact for a linear transform with independent errors; they are not a first order approximation. Only `tikhonov_gcv_u` uses a first order method (the first derivative of the score), because the score is quadratic in the signal.

## Exact and measured settings

In the Wiener functions the kernel and the chosen regularisation (`nsr`, or the value that `tikhonov_gcv_u` picks) are exact settings: they have no uncertainty, and the bias of the regularisation is not in the number. Only the signal (`std_dev`) and, in the convolution and correlation functions, the kernel (`std_dev_k`) are measured.
