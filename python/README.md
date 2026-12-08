# pyrmathconv

Python package of the Rust crate `ricemath-conv`: discrete convolution, correlation, the radix-2 FFT
and Wiener deconvolution. The wheel holds the C library of the crate and loads it with `ctypes`.
It has no runtime dependency.

```sh
pip install pyrmathconv
```

```python
import pyrmathconv
```

The functions, error classes and buffer rules are in `docs/python.md` of the repository
<https://github.com/ricemath/ricemath-conv-rust>.
