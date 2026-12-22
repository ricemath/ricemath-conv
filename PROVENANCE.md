# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (route O: direct sums at 50 digits, DFT sums at 60 digits), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float32 and float64 mirror of the stated methods (tolerance factors); exact int64 sums of the large cases; `numpy.fft` for route X of the circular and Wiener rows |
| scipy | 1.18.1 | BSD-3-Clause | documentation | `scipy.signal.convolve`, `correlate`, `fftconvolve`, `oaconvolve` called for route X values; source not read |
| Python standard library | 3.14.4 | PSF | documentation | `fractions.Fraction` for route S (exact sums); the generator and the gate checks |
| Textbooks of digital signal processing and numerical analysis (for example Oppenheim and Schafer; Higham; Gonzalez and Woods) | - | copyright | not read | the definitions and error bounds as recalled (`read: none`) |
| J. W. Cooley and J. W. Tukey, the radix-2 FFT (1965) | - | - | not read | the algorithm as recalled (`read: none`) |
| scipy.signal and numpy.fft source, rustfft, fft-convolver, FFTW, pocketfft, ROOT RooFFTConvPdf | - | BSD-3-Clause, BSD-3-Clause, MIT OR Apache-2.0, MIT, GPL, BSD-3-Clause, LGPL | not read | convolution and FFT libraries: not read, not ported |
| Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. | - | public interface facts only | recalled, no source read | own interoperability declarations |

Values: mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (Python 3.14.4, the oracle environment of the
owner). The generator calls these packages for values. Their source code was not read.

The Rust code is written new from the mathematics: the direct sums, the iterative radix-2 FFT with
per-index twiddles, convolution by zero padding, overlap-add, overlap-save, the cost model and the
Wiener filter. No upstream code is ported. The mode rules `full`, `same` and `valid` follow the
documented behaviour of scipy.signal (observed outputs, not its source).

Statement: the authors did not read, translate or run the source or tests of any convolution or FFT
library while writing this repository (scipy and numpy were called as packages for values only).
Nothing was downloaded.

## Citations

Each citation of the specs has a source, a locator and a `Read` value (`direct`, `via` or `none`).
In the seed every citation is `none`: no source text was read, and every locator is `missing`.

| Source | Used for | Locator | Read |
|---|---|---|---|
| Oppenheim and Schafer, *Discrete-Time Signal Processing* | discrete convolution and correlation | missing | none |
| Cooley and Tukey (1965) | radix-2 decimation-in-time FFT; textbook zero-padding convolution, overlap-add and overlap-save | missing | none |
| Higham, *Accuracy and Stability of Numerical Algorithms* | sum-of-products and FFT rounding bounds | missing | none |
| Gonzalez and Woods, *Digital Image Processing* | Wiener deconvolution with constant noise-to-signal ratio | missing | none |
| SciPy `signal.convolve` | `full`, `same`, `valid` rules from observed package outputs; textbook operation counts supply the crate's stated cost model | missing | none |
| Textbook linear and FFT-convolution lengths | derived from definitions | missing | none |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
