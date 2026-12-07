# demand-e2d9c7658f684f81abafd32ce2a00c07 (CONV-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB)

Plan: make wasm/js an npm package (package.json files/version/publishConfig), load() with no argument reads conv.wasm next to conv.js,
wasm/build-npm.sh builds and copies wasm + licences (git-ignored), README, .github/workflows/npm.yml (OIDC, pinned shas),
and wasm/tests/package.mjs (node --test: npm pack, install offline, load(), fixture value). Why: owner order 2026-12-07.

- read package.json, conv.js, gate.sh, ci.yml; start editing.
- package.mjs passes (3 tests, 8 s); README and npm.yml written; next: replay check, lint checks, commit
- replay.mjs has 19 pre-existing differences at base 91942db (not in gate); left it out of npm.yml with a comment. Running gate.
- 2026-12-07T23:06:58Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e2d9c7658f684f81abafd32ce2a00c07.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/conv.d.ts, wasm/js/conv.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:07:59Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e2d9c7658f684f81abafd32ce2a00c07.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/conv.d.ts, wasm/js/conv.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:09:02Z launcher: no commit for 60 s; 368 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e2d9c7658f684f81abafd32ce2a00c07.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/conv.d.ts, wasm/js/conv.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:10:08Z launcher: no commit for 60 s; 434 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e2d9c7658f684f81abafd32ce2a00c07.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/conv.d.ts, wasm/js/conv.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:11:10Z launcher: no commit for 60 s; 495 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e2d9c7658f684f81abafd32ce2a00c07.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/conv.d.ts, wasm/js/conv.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:12:10Z launcher: no commit for 60 s; 556 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e2d9c7658f684f81abafd32ce2a00c07.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/conv.d.ts, wasm/js/conv.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:13:12Z launcher: no commit for 60 s; 617 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e2d9c7658f684f81abafd32ce2a00c07.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/conv.d.ts, wasm/js/conv.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:14:13Z launcher: no commit for 60 s; 679 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e2d9c7658f684f81abafd32ce2a00c07.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/conv.d.ts, wasm/js/conv.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:15:13Z launcher: no commit for 60 s; 739 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e2d9c7658f684f81abafd32ce2a00c07.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/conv.d.ts, wasm/js/conv.js, wasm/js/package.json, wasm/tests/package.mjs.
- gate running (49 steps done, at XLL); about 5 min of budget left after it; final commit next
- final: all work written; package.mjs passes; gate at last step (XLL wine) when committing
- 2026-12-07T23:17:54Z launcher: no commit for 60 s; 900 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e2d9c7658f684f81abafd32ce2a00c07.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/conv.d.ts, wasm/js/conv.js, wasm/js/package.json, wasm/tests/package.mjs.
- gate finished: GATE GREEN (all code changes were in the tree it checked). Done.
