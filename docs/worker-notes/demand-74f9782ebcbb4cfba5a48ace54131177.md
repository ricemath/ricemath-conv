Implement the Wiener deconvolution row using the documented private FFT method.
Read repository rules, specification, shared helpers and replay models first.
Write Rust replay and recovery tests and verify failure before implementation.
Limit row edits to the Wiener module, test and spec; this required note records progress.
Run focused tests and the declared gate, preserving generated fixtures.
Replay and route P tests fail with the expected missing-function import; implemented the documented FFT filter and ordered validation, then marked the spec implemented.
All five Wiener tests pass, including both replay counts (18, 9, 9); the gate found a complex test-table type, now factored into an alias before rerunning the gate.
