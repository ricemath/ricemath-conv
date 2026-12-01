# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the oracle environment of the
owner). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only oracle text: the input rules and mode windows; route O (mpmath direct sums, DFT sums for Wiener) and route S (exact `Fraction` scatter sums; the Wiener normal equation in the time domain); the length helpers and the cost model with a second form by loops; the analytic pairs (Gauss, ex-Gaussian). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the stated methods: the direct sums, the radix-2 FFT, FFT convolution, overlap-add, overlap-save and Wiener. It sets the tolerance factor `K` of each norm family. It is not code under test. |
| `gen_fixtures.py` | The cases (test numbers; seeded random signals; the analytic grids; the hard cases). Writes `values.tsv`, `values_f32.tsv`, `exact.tsv` and `MANIFEST`. Route X is scipy.signal and numpy.fft. It stops when routes O and S differ, when a mirror error passes its factor, or when an analytic pair does not fit. |

Run from the repository root (about 2 minutes):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the
gate fails until the generator is run again. Function rows do not run it and do not edit this directory.
