# Worker notes demand-cd75bb0668db4f68ac4b664a5eb6e83e
- Plan: point repository/homepage/bugs at ricemath/ricemath-conv in Cargo.toml files and wasm/js/package.json.
- Add checks to wasm/tests/package.mjs for repository, homepage, bugs, version, and no ricemath-conv-rust in tarball.
- Run node --test wasm/tests/package.mjs, then tools/gate.sh.
- Edited Cargo.toml repository and package.json fields. Next: package.mjs checks.
- build-npm.sh and shell pipes need approval; conv.wasm missing so pack test fails. Trying gate.
- 2026-12-09T13:33:12Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-cd75bb0668db4f68ac4b664a5eb6e83e.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T13:34:12Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-cd75bb0668db4f68ac4b664a5eb6e83e.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T13:35:13Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-cd75bb0668db4f68ac4b664a5eb6e83e.md, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-09T13:36:13Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-cd75bb0668db4f68ac4b664a5eb6e83e.md, wasm/js/package.json, wasm/tests/package.mjs.
