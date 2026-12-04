Implement the authorized XLL UDF and fixture replay row in its four named C files.
Read PLAN.md, provenance, ABI and existing harness before changing behavior.
Write replay coverage first, then add shape helpers and registration rows.
Run focused native checks and the declared gate; report unavailable platform checks explicitly.
Confirmed gate compiles harness.c alone: replay.c must be included from the harness. The four seed UDFs need 27 more rows and range-aware shape helpers.
