Repair attempt: inspect the existing Wiener spectrum generator and repository rules.
Fix the reported import, typing, and bloat findings within the authorized file set.
Validate with the focused Rust tests and tools/gate.sh; record outcomes here.
Reproduced six pyright errors plus vulture/refurb findings; the focused Rust suite passed before edits. Reusing existing DFT and serialization helpers removes two functions.
Generator regeneration succeeded in the oracle environment; both data files retain their original SHA-256 hashes. Ruff passes; full gate and post-check tools are running.
