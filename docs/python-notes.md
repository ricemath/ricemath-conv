# pyrmathconv: notes for Python users

## Number types

A function takes Python floats and integers as samples.
The standard functions use double precision (f64).
The functions with the suffix `_f32` use single precision.
An `_f32` function rounds each input to single precision.
A sample result is a Python float.
A length function returns an `int`.

```python
import pyrmathconv as rc

print(rc.output_len(3, 2, 0))
print(rc.output_len(3, 2, rc.Mode.FULL))
```

## Sequences and buffers

An input signal is any sized iterable of numbers.
You can give a list, a tuple or an `array.array`.
An output buffer and a scratch buffer must be writable buffers.
Use `array.array("d")` for f64 and `array.array("f")` for f32.
A function returns the number of values that it wrote.
A buffer that is not writable raises `TypeError`.
The package does not use NumPy.

```python
from array import array

import pyrmathconv as rc

out = array("d", [0.0] * 4)
print(rc.convolve((1, 2, 3), array("d", [0.5, 0.25]), rc.Mode.FULL, out))
print(list(out))
```

The package reads the bytes of an output buffer as samples of the type of the function.
A buffer with a wrong item size does not raise an error.
A scratch buffer for a complex calculation holds two samples for each complex value.

## NaN and infinity

A NaN or infinite input sample is not an error.
It changes only the outputs that use it.
The functions `convolve_auto` and `correlate_auto` use the direct method for such an input.

```python
import math
from array import array

import pyrmathconv as rc

out = array("d", [0.0] * 4)
rc.convolve([math.nan, 1.0], [0.5, 0.25], rc.Mode.FULL, out)
print(list(out))
```

## Errors

Every failed call raises a subclass of `ConvError`.
The class depends on the kind of the C status.

| Kind | Python class | Also a |
|---|---|---|
| 1 | `InvalidInputError` | `ValueError` |
| 2 | `NoValueError` | `ArithmeticError` |
| 3 | `NullPointerError` | `ValueError` |
| 4 | `PanicError` | `RuntimeError` |
| 5 or other | `UnknownConvError` | none |

`LibraryNotFoundError` is an `OSError`.
The package raises it when the C library is not found.

An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`name` is the name of the argument that failed.
`position` is the place of that argument in the C call, counted from zero.
A slice argument in the C call is followed by its length.
So `position` can be larger than the place in the Python call.
The fields `expected`, `found`, `index`, `expected_value` and `found_value` are `None`
when the library did not set them.
The compiled module always sets these five fields to `None`.

```python
from array import array

import pyrmathconv as rc

try:
    rc.convolve([1.0, 2.0], [1.0], 5, array("d", [0.0] * 2))
except rc.InvalidInputError as error:
    print(error.kind_name, error.name, error.reason)
    print(isinstance(error, ValueError))
```

## Keyword arguments

Each argument has the name of the argument of the Rust function.
The output buffer comes before the scratch buffer.
You can give an argument by position or by keyword.
No argument has a default value.
The Rust argument `lambda` has the name `lambda_` in Python.

```python
from array import array

import pyrmathconv as rc

out = array("d", [0.0] * 4)
print(rc.convolve(k=[0.5, 0.25], x=[1.0, 2.0, 3.0], mode=0, out=out))
```

## Mode and Method

`Mode` and `Method` are `IntEnum` classes.
`Mode` has `FULL` (0), `SAME` (1) and `VALID` (2).
`Method` has `DIRECT` (0), `FFT` (1) and `OVERLAP_ADD` (2).
A function takes the enum member or its integer value.
A mode that is not 0, 1 or 2 raises `InvalidInputError`.
`choose_method` returns the method as an `int`.

```python
import pyrmathconv as rc

print(rc.Mode.SAME == 1)
print(rc.choose_method(1000, 100, False, True))
```

## Threads and the GIL

The compiled module releases the GIL while it runs the Rust code.
The ctypes layer calls the C library through `ctypes`, which releases the GIL during a call.
The C library has no state.
Do not share one output, scratch or history buffer between threads.
`python/tests/test_threads.py` runs every function from 8 threads.
Each result equals the serial result.

## Source package and free-threaded Python

The `sdist` job of `wheels.yml` builds the source package with `maturin sdist`.
It holds no built C library: the pyo3 module links the `capi/` crate as a Rust library, and `src/keep.rs`
(made by `tools/gen_keep.py`) keeps the C functions in the module file, which the ctypes layer loads last.
The `freethreaded` job builds the wheels for Python 3.14t with `--no-default-features --features free-threaded`,
because the abi3 wheels cannot run there and PyO3 has no free-threaded build below 3.14.

## Compiled module or ctypes layer

The wheel has a compiled pyo3 module and a ctypes layer.
The package uses the compiled module when it can import it.
Otherwise it uses the ctypes layer.
Both give the same names, parameters and error classes.
The results have the same bits.
To see which one is in use, run this code:

```python
import pyrmathconv as rc

print(rc.convolve.__module__)
```

It prints `pyrmathconv._native_pyo3` for the compiled module.
For the ctypes layer it prints `pyrmathconv._functions`.

## Differences from the Rust API

- A Python function writes into a buffer that you give.
  It returns the number of values written, not a `Result`.
- A failed call raises an exception, not an `Error` value.
- A signal is a sequence of numbers, not a Rust slice.
- The Python names are the Rust names in snake case.
  The `_f32` form is a separate function and not a type parameter.
- `__version__` is the version text of the C library.
