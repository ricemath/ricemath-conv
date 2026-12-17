# Notes: CONV-R-PACKAGE-IN-R-DIRECTORY
Plan: R package in r/ calling capi (.Call wrappers in r/src/*.c, built against the static lib from capi/).
Tests in r/tests/testthat replay tests/fixtures; gate step in tools/gate.sh; r/README.md user page; check_pages.py update.
- 1m: read AGENTS.md, header, gate.
- 6m: design: one .Call dispatcher, _f32 via single=TRUE; writing C glue
