Continue the retained JavaScript binding implementation and resolve the reported documentation/gate failures.
Read repository rules and provenance before reviewing permitted source files.
Keep MATLAB unchanged; verify the already merged baseline addresses the mechanical findings.
Run focused JavaScript and Excel importer checks, then the offline project gate.
Corrected shared JavaScript descriptions and documented optional uncertainty mappings; replaced the banned Excel wording. Next: focused replay and documentation tests.
Documented each supported raw uncertainty operation through its JavaScript option overload, rather than listing supported operations as unavailable. The shared page checker passes.
Verified MATLAB equals merged source head exactly. Gate passed page validation and then exposed formatting in retained wasm/src/extra.rs; applied crate formatter.
Focused JavaScript uncertainty/header/propagation tests and executable README examples all pass (10 tests, under four seconds total). Fixing retained WASM lint/MSRV failures before rerunning the gate.
WASM workspace clippy now passes without exceptions; used byte-preserving signed/unsigned conversion compatible with the declared MSRV. Added extended JavaScript checks to the project gate; running full Excel importer replay.
Excel replay passed all 2615 supported f64 cases with no unbound rows. Its build test needs target/wasm prepared as in the gate; prepared it and reran. Legacy raw WASM replay exposes the native/wasm integer-width boundary cases.
All 20 Excel tests pass after gate-equivalent module preparation. Full offline gate remains in progress; MATLAB source remains untouched.
Raw WASM replay now verifies 32-bit size rejection and saturated costs explicitly; all 3390 rows pass. Full gate stopped at a read-only staticcheck cache outside the checkout; rerunning with a writable temporary XDG cache.
Gate rerun continues with a writable temporary tool cache; native-width and WASM-width replay checks both remain covered.
Gate rerun continues with a writable temporary tool cache; native-width and WASM-width replay checks both remain covered.
Gate rerun continues with a writable temporary tool cache; native-width and WASM-width replay checks both remain covered.
Gate rerun continues with a writable temporary tool cache; native-width and WASM-width replay checks both remain covered.
Gate rerun continues with a writable temporary tool cache; native-width and WASM-width replay checks both remain covered.
Gate rerun continues with a writable temporary tool cache; native-width and WASM-width replay checks both remain covered.
Completed: XDG_CACHE_HOME=/tmp/conv-task-cache nice -n 10 tools/gate.sh exited zero with GATE GREEN as its final line. MATLAB matches merged source head; focused JS/README (10), Excel (20), and raw WASM replay (3390 rows) pass.
