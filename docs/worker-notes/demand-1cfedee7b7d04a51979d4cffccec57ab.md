# CONV-OWNER-FIX-CI-RUNS-THE-GATE-SCRIPT

Will make tools/gate.sh fail (exit 1, no SKIPPED) when a required tool or Rust target is missing, put tool folders on PATH once at the top, and add fail/require_tool/require_target plus one prerequisite block before any build.

The only new file is .github/workflows/gate-prerequisites.mjs (node:test): one missing tool or target per case, a failing rustup, and workflow `uses:` pin checks. A gate step runs that test right after the block, and another step checks action pins.

Leave file-not-present guards (no C/JS files, excel/manifest.xml, excel/tools/addin.mjs). Drop tool-skip paths and the have/have_go/xll_ready helpers. Office.js tools under RICEMATH_JS_TOOLS become required.

Read the current gate (13 SKIPPED paths, have/have_go/xll_ready). A sibling gate already uses fail/require_tool/require_target before any cargo call. Next: put that block at the top of this gate, drop tool skips, keep file guards, add the node:test.

Edited tools/gate.sh: PATH once, fail/require_tool/require_target, prerequisite block, pin step, file-only SKIPPED guards. Next: write gate-prerequisites.mjs and run it.

node --test .github/workflows/gate-prerequisites.mjs: 47 passed in about 1 s. This box has every required tool except the Rust target x86_64-pc-windows-gnu, so the real gate stops at require_target. Running the body through the Excel steps on a temp copy to check the unwrapped commands.
- 2026-12-04T17:25:40Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md.
- 2026-12-04T17:26:41Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md.
- 2026-12-04T17:27:41Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md.
- 2026-12-04T17:28:42Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md.
- 2026-12-04T17:29:43Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md.
- 2026-12-04T17:30:43Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md.
- 2026-12-04T17:31:43Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md.
- 2026-12-04T17:34:47Z launcher: no commit for 60 s; 698 s elapsed. Files changed so far: docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md, tools/gate.sh.
- 2026-12-04T17:37:22Z launcher: no commit for 60 s; 853 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md, tools/gate.sh.
- 2026-12-04T17:38:23Z launcher: no commit for 60 s; 914 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md, tools/gate.sh.
- 2026-12-04T17:39:25Z launcher: no commit for 60 s; 975 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md, tools/gate.sh.
- 2026-12-04T17:41:27Z launcher: no commit for 60 s; 1098 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md, tools/gate.sh.
- 2026-12-04T17:42:29Z launcher: no commit for 61 s; 1160 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-1cfedee7b7d04a51979d4cffccec57ab.md, tools/gate.sh.
