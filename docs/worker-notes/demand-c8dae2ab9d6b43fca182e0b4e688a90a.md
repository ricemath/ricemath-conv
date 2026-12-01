Will inspect PLAN.md and the existing method implementation and tests.
Will preserve the specified cost formulas and deterministic choice while correcting the overlap-add monotonicity property.
Will add the owner-requested boundary regression, update method documentation and spec, and run focused Rust tests and tools/gate.sh.
Baseline focused tests: both replay counts pass; unconditional overlap-add monotonicity fails at nx=59, nk=4 as expected. Corrected property to compare equal FFT block lengths, added the requested boundary regression, and documented the rule in rustdoc and spec; formulas and method choice are unchanged.
