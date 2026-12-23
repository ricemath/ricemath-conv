Inspect the plan, provenance rules, and merged bindings before making changes.
Complete the expanded language bindings and their acceptance coverage within the authorized paths.
Use focused language checks to resolve failures, then run tools/gate.sh to verify the final state.
Keep the Rust core and generated fixture values unchanged.
Initial gate passes fixture integrity, specs, pages, formatting and Rust clippy; C uncertainty wrappers exist, but expanded binding coverage is incomplete. Next inspect ABI support and repair the first failing language checks.
Added a failing C volume test (missing symbol confirmed), then implemented the three-dimensional exports and uncertainty workspace length helpers; running the focused C suite next.
