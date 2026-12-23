I will inspect the repository plan and current Python bindings before changing code.
I will fill the required binding and uncertainty gaps using the existing C ABI.
I will validate coverage, fixtures, uncertainty behavior and documentation offline.
I will keep changes within Python, documentation and gate tooling and run the project gate.
The header has real-only C uncertainty exports; I am adding those bindings and preserving the buffer API, with Python complex linear propagation above the real calls.
