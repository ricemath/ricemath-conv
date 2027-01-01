# C library

Build with `cargo build --release -p ricemath-conv-capi`.
See [the C API page](../docs/c-api.md) for the ABI and examples.

## Number types

The plain form uses `double`. The `_f32` form takes and returns `float`
for real values; counts still use `size_t`. The `_ratio` form takes
`rm_ratio { int64_t num; int64_t den; }`. A zero denominator is an error.
The `_i64` form takes `int64_t`; an `int32_t` fits without loss.
These explicit integer forms are necessary because C silently converts
`int64_t` to `double`, including integers above 2^53.

For example, `rm_conv_gaussian_kernel_len(2.0, 4.0, &out, NULL)` sets
`out` to `17`. `rm_conv_gaussian_kernel_len_f32(2.0f, 4.0f, &out, NULL)`
also gives `17`. With `rm_ratio sigma = {2, 1}, truncate = {4, 1}`,
`rm_conv_gaussian_kernel_len_ratio(sigma, truncate, &out, NULL)` gives `17`.
`rm_conv_gaussian_kernel_len_i64(2, 4, &out, NULL)` gives `17`.
All four calls return `RM_CONV_OK`.

```c
size_t single = 0, ratio = 0, integer = 0;
rm_ratio sigma = {2, 1}, truncate = {4, 1};
int32_t code = rm_conv_gaussian_kernel_len_f32(2.0f, 4.0f, &single, NULL);
code |= rm_conv_gaussian_kernel_len_ratio(sigma, truncate, &ratio, NULL);
code |= rm_conv_gaussian_kernel_len_i64(2, 4, &integer, NULL);
printf("%d %zu %zu %zu\n", (int)code, single, ratio, integer);
```

```text
0 17 17 17
```

Rounded ratio forms round a nonintegral ratio once to `double`.
Integral inputs, including reduced integral ratios, must be exactly
representable in `double`: 9007199254740993 is an error. Invalid inputs
leave the result unchanged. Values above the finite range of `float`
reach a float parameter as infinity and follow that function's nonfinite
input rule. There are no exact scalar ratio results in the current index;
the supported scalar form returns an integer count.

The following indexed forms are unavailable in this C ABI:

- `rm_conv_find_peaks_ratio`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_find_peaks_i64`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_area_ratio`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_area_i64`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_area_baseline_ratio`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_area_baseline_i64`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_noise_std_ratio`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_noise_std_i64`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_snr_ratio`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.
- `rm_conv_peak_snr_i64`: the existing binding has array or structure inputs and no workspace for converting their real fields without library allocation.

Forms marked `-` in `docs/number-forms.tsv` are not added. Existing names stay available.
