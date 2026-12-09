Plan: rewrite wasm/js/README.md (npm page), add wasm/tests/readme.mjs, call it from tools/gate.sh, edit docs/wasm.md and README.md.
Why: owner order to publish @ricemath/conv; the npm page must work alone.
The test copies conv.js and the built wasm into a temp node_modules and runs the example.
Wrote README, test, docs, gate call; readme.mjs 4/4 pass, readme_for_users pass. Full gate not run (needs approval).
