Plan: set ci.yml on-block to the new text, update any test reading old line, add CHANGELOG line, keep gate green. Reviews failed on gate prereq test and on .github/workflows/gate-prerequisites.mjs (out of scope; restore base).
Restored gate-prerequisites.mjs to base (out of scope). It asserts old on-line; needs owner scope decision -> NEEDS_OWNER.
Final: ci.yml + CHANGELOG done at HEAD; mjs at base; gate red on test 84 -> NEEDS_OWNER.json (scope). Stopping.
