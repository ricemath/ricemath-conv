# pyrmathconv wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each platform below.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `manylinux_*_x86_64` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `manylinux_*_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_*_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_*_arm64` |
| Windows | x64 | `windows-2022` | `win_amd64` |

The workflow sets `manylinux: auto` for the Linux wheels.
It builds the C library inside the manylinux container.
So the glibc version of the library matches the wheel tag.
The workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0` for the macOS wheels.
A musllinux wheel is not built.
A wheel with `py3-none` tags is not built.

## What is inside a wheel

A wheel built on Linux x86_64 with the command of `tools/gate.sh` has these files:

- The compiled pyo3 module `pyrmathconv/_native_pyo3.abi3.so`.
  On Windows the file has the suffix `.pyd`.
- The C library of `capi/` in `pyrmathconv/_lib/`.
  The file is `libricemath_conv_capi.so` on Linux.
- The ctypes layer: `_native.py`, `_functions.py` and `_errors.py`.
- `__init__.py` and the stub files `__init__.pyi` and `_native_pyo3.pyi`.
- The marker file `py.typed`.
- The folder `.dist-info` with `METADATA`, `WHEEL`, `RECORD` and a CycloneDX file in `sboms/`.

`import pyrmathconv` uses the compiled module.
It uses the ctypes layer when the compiled module cannot be imported.

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.9 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How the workflow runs

The workflow starts on a tag that begins with `v` and on a manual start.
Each platform job builds the C library and the wheel.
It installs the wheel in a new virtual environment.
It runs `python/tests/test_replay.py` and `python/tests/test_pyo3_wheel.py` against the installed wheel.
The workflow keeps each wheel as a workflow artifact with the name `wheels-<runner>-<cpu>`.
The workflow has no publish step.
It uses no secret.
