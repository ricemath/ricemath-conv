Plan: add the ada/ crate (gpr, alire.toml, gnatcheck rules), package Ricemath_Conv with error and result types, AUnit tests, and the Ada gate steps.
Why: owner decision D49, part 1 of the Ada port. Go port in go/ is the guide, src/ the definition.
Gate edits: tools/gate.sh, gate-prerequisites.mjs, gate-setup.sh. No rust-toolchain change (no new Rust target).
