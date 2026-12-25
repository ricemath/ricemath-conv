Start: inspect state vs base, find retained review findings, continue bindings.
Found: C and C# done by prior run; Java/Python/Perl/etc. deferred. Doing Java next.
Java: Conv.java run() helper + generated methods (tools/gen_java_baseline_peaks.py); next Java tests then compile
Java done and Replay passes (183 fns, 14 baseline/peak rows). Next: Python ctypes/pyo3.
Python ctypes _baseline.py works; next pyi, keep.rs, mjs test, then docs pages
Python done (ctypes, pyi, keep.rs regenerated, mjs scenario passes). Next: docs pages python/java/functions, bindings-coverage.mjs
python page + test done. Next functions.md note, CHANGELOG/java README, then try gate pieces; Perl/MATLAB/R/Fortran/COBOL/XLL likely not reachable
committed; header regenerated, lint ok? checking. Remaining: Perl/MATLAB/R/Fortran/COBOL/XLL not done
Final: Java+Python done and tested; lint/pages/gen_capi ok. Not done: Perl, MATLAB/Octave, R, Fortran, COBOL, XLL (gate not run in full).
