# Install pyrmathconv

## Install from PyPI

Run this command:

```sh
pip install pyrmathconv
```

The package needs CPython 3.11 or later (`requires-python = ">=3.11"`).
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathconv
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathconv
```

## Check the install

Run this code.
It uses the example of the package README.

```python
from array import array

import pyrmathconv as rc

x = [1.0, 2.0, 3.0]
k = [0.5, 0.25]
n = rc.output_len(len(x), len(k), rc.Mode.FULL)
out = array("d", [0.0] * n)
written = rc.convolve(x, k, rc.Mode.FULL, out)
print(written, list(out))
```

It prints this line:

```text
4 [0.5, 1.25, 2.0, 0.75]
```

## Build from source

Use this procedure when no wheel matches your platform.
The steps are for Linux.

1. Install the Rust version that `rust-toolchain.toml` names (the `stable` channel).
2. Install `maturin` 1.9 or later and before 2.
3. Build the C library in the root folder of the repository:

   ```sh
   cargo build --release --locked -p ricemath-conv-capi
   ```

4. Copy the C library into the package:

   ```sh
   mkdir -p python/pyrmathconv/_lib
   cp target/release/libricemath_conv_capi.so python/pyrmathconv/_lib/
   ```

5. Build the wheel with the command of `tools/gate.sh`:

   ```sh
   cd python
   maturin build --quiet --release --locked --offline -i python3 --target-dir ../target/pyo3 -o ../target/wheels
   ```

6. Install the wheel:

   ```sh
   cd ..
   pip install target/wheels/pyrmathconv-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
On macOS, copy `libricemath_conv_capi.dylib`.
On Windows, copy `ricemath_conv_capi.dll`.

## Use your own C library

The package loads a C library through `ctypes`.
It looks in this order:

1. The file that the environment variable `RICEMATH_CONV_LIB` names.
2. The folder `_lib/` next to `_native.py` (an installed wheel).
3. The folder `target/release/` of the repository.

When `RICEMATH_CONV_LIB` is set, the package tries only that file.
Set it to the path of a library that you built:

```sh
RICEMATH_CONV_LIB=target/release/libricemath_conv_capi.so python3 -c "import pyrmathconv"
```

## Error when no library is found

When no library loads, `import pyrmathconv` raises `LibraryNotFoundError`.
This error is a subclass of `OSError`.
The message names the value of `RICEMATH_CONV_LIB`, the wheel library and the repository library.
It has this form:

```text
library not found: RICEMATH_CONV_LIB=None, <wheel library> or <repository library>
```

## Uninstall

Run this command:

```sh
pip uninstall pyrmathconv
```
