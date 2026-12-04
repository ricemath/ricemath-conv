Implement the authorized XLL UDF and fixture replay row in its four named C files.
Read PLAN.md, provenance, ABI and existing harness before changing behavior.
Write replay coverage first, then add shape helpers and registration rows.
Run focused native checks and the declared gate; report unavailable platform checks explicitly.
Confirmed gate compiles harness.c alone: replay.c must be included from the harness. The four seed UDFs need 27 more rows and range-aware shape helpers.
Added the initial failing replay hook and compiled it. Added all 27 UDF rows and range/buffer helpers; cross-compilation is available, but the Rust windows-gnu target is absent, so the normal wine link step will be skipped.
Implemented typed GetProcAddress replay dispatch, END/count checks, independent header coverage and one C-bit comparison per UDF. Running the focused cross-compiler checks and full gate now; the Windows Rust target remains unavailable.
Cross-compiling the full harness now passes -Werror. Corrected generated macro stringification and portable count printing. Started native replay through temporary Windows-call shims to verify math paths despite the missing Windows Rust target.
Native execution found and fixed the axis wire parser counting shape values twice. Addressing strict lint findings (declaration isolation and const correctness); gate has reached Rust tests with earlier checks passing.
All 2,634 f64 fixture rows replayed with identical bits/errors; 756 f32 rows counted separately. Added nonnumeric-sample rejection checks. Refactored replay parsing and dispatch to satisfy complexity lints; source UDF clang-tidy is clean.
The gate caught a lint-baseline restriction on the intentional replay.c include. Removed the exception and testing a named implementation include without changing lint settings or protected files. Native replay and sample rejection checks remain green.
Removed the include lint exception, converted bit checks to uint64_t via memcpy, and replaced long dispatch branches with tables. The full gate is running again; no lint baseline or protected path was changed.
The .c include still needs resolution under clang-tidy without a baseline exception. Testing the angle include form used for an implementation translation unit; all replay differences remain zero.
