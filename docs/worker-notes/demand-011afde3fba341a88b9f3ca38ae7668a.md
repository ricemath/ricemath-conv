Implement the Python fixture replay tests in python/tests/test_replay.py.
Inspect the Rust fixture output, JavaScript replay, and Python bindings to preserve bits and error details.
Run focused Python checks, verify missing-variable failure, and run the declared project gate.
Only the named test file and this required worker record will change; no git writes.
Replay format and all 31 function layouts inspected; matching WASM preflight errors and caller buffers next.
Missing RICEMATH_CONV_RESULTS correctly fails both tests. Implemented all layouts; focused replay and lint now running. Native output has no C argument-position bits; comparison documents transport normalization.
Focused replay passes after splitting adapters for lint complexity limits; ruff check is clean. Full project gate started; checking protocol edge cases while it runs.
Confirmed exact native END count: 3390 rows (earlier progress count corrected). Replay completes in 0.62 seconds. Added missing-variable, malformed-stream, and deliberate bit/status/field corruption checks.
