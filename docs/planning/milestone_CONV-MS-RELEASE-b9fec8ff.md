# Milestone CONV-MS-RELEASE-b9fec8ff: Release: the next version

- CONV-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/conv: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | e241b0c622ff88cdb4fe4e3c6158843f42b1f928
- CONV-PYTHON-PYO3-PYRMATHCONV | Python pyrmathconv by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - CONV-PYTHON-PYO3-PYRMATHCONV-1 | pyo3 Cargo package and typed exception classes for pyrmathconv._native_pyo3 | 00af68e772fbfa03f730007350f4f64bb17835f4
    - CONV-PYTHON-WHEEL-PYRMATHCONV | Python wheel pyrmathconv: the Rust C library inside a platform wheel, import package pyrmathconv, gate step, wheel workflow | 5a15b66563bcfb27abf536ae08c3f85712a65144
  - CONV-PYTHON-PYO3-PYRMATHCONV-2 | pyo3 functions with the same names, parameters and defaults as the ctypes package, with stubs and a parity test | 4fce55af10194654f25c2101a422e9ff6561bcd8
  - CONV-PYTHON-PYO3-PYRMATHCONV-3 | pyo3 replay with equal bits, maturin wheel switch, wheels workflow and docs | b1d8297aa013a7bddcf903862ff8ea514b2e858d
