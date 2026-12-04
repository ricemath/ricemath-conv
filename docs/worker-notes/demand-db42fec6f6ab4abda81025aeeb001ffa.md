Implement the authorized XLL UDF and fixture replay row in its four named C files.
Read PLAN.md, provenance, ABI and existing harness before changing behavior.
Write replay coverage first, then add shape helpers and registration rows.
Run focused native checks and the declared gate; report unavailable platform checks explicitly.
Confirmed gate compiles harness.c alone: replay.c must be included from the harness. The four seed UDFs need 27 more rows and range-aware shape helpers.
Added the initial failing replay hook and compiled it. Added all 27 UDF rows and range/buffer helpers; cross-compilation is available, but the Rust windows-gnu target is absent, so the normal wine link step will be skipped.
Implemented typed GetProcAddress replay dispatch, END/count checks, independent header coverage and one C-bit comparison per UDF. Running the focused cross-compiler checks and full gate now; the Windows Rust target remains unavailable.
