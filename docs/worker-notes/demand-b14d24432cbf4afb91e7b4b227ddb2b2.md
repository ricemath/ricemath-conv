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
