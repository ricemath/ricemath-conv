Inspect the plan, provenance rules, and merged bindings before making changes.
Complete the expanded language bindings and their acceptance coverage within the authorized paths.
Use focused language checks to resolve failures, then run tools/gate.sh to verify the final state.
Keep the Rust core and generated fixture values unchanged.
Initial gate passes fixture integrity, specs, pages, formatting and Rust clippy; C uncertainty wrappers exist, but expanded binding coverage is incomplete. Next inspect ABI support and repair the first failing language checks.
Added a failing C volume test (missing symbol confirmed), then implemented the three-dimensional exports and uncertainty workspace length helpers; running the focused C suite next.
C volume tests now compile; exact integer ABI added with signed high/unsigned low limbs and caller-owned aligned staging. Initial full gate stopped at staticcheck because its default cache is read-only; rerun with a writable cache environment.
Focused C tests pass: original uncertainty checks, volume mode bit parity, and exact direct/NTT paths with wide signed results. Added Java FFM methods for every missing C symbol; checking compilation and clippy.
Java compiles; adding executable uncertainty and wide-integer checks. Tightened C uncertainty validation before value writes so invalid standard deviations leave outputs untouched.
C and Java user pages now document all expanded functions with units and a measured-sample example. Java header coverage sees 105 functions; fixing the integer output capacity inference before the expanded runtime tests. Full gate restarted with a writable cache.
Java expanded tests pass for both precisions: eight uncertainty families preserve value bits, match direct variances, reject invalid deviations and return zero uncertainty. Java wide integers and volume calls pass; C page sections/examples and Java javadoc pass. Added C recovery and f32 volume uncertainty parity tests.
The added C recovery test correctly exposed a no-corner input in its L-curve setup; replace that setup with the successful analytic signal used by the core property tests, without changing core behavior or fixtures. The gate has passed Rust/no_std and is checking Go.
The C/Java implementation boundary is in place and documented. Remaining scope is WASM/JavaScript, Python, Go, MATLAB generator/replay, XLL and Office integration; none of their coverage lists or checks were weakened. Continue validation before handing off this unfinished row.
All six focused C tests pass, including the corrected L-curve signal; moved signal construction into a helper to satisfy the 80-line lint limit. Remaining acceptance criteria cannot be claimed across languages until the continuation implements the other bindings.
