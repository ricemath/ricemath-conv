Plan: port baseline+peaks to go first (copy resampling/smoothing port pattern), then ada, wasm, excel, pages. Commit after each.
Go baseline.go+peaks.go written and vet clean; next Go tests, commit, then ada
Go code+tests done, committed; docs_test may need doc entries; next ada
Ada baseline pkg compiles; writing ada peaks, then ada tests (part12)
- 2026-12-25T02:14:18Z launcher: no commit for 60 s; 401 s elapsed. Files changed so far: ada/src/ricemath_conv-baseline.adb, ada/src/ricemath_conv-baseline.ads, ada/src/ricemath_conv-peaks.adb, ada/src/ricemath_conv-peaks.ads, ada/tests/src/part12_tests.adb, ada/tests/src/part12_tests.ads, ada/tests/src/run_tests.adb, docs/worker-notes/demand-feff112bb70e4a4aa1293dececfa36b5.md, go/baseline.go, go/baseline_peaks_test.go, go/peaks.go, go/resample_smoothing_test.go.
- 2026-12-25T02:16:20Z launcher: no commit for 60 s; 523 s elapsed. Files changed so far: ada/src/ricemath_conv-baseline.adb, ada/src/ricemath_conv-baseline.ads, ada/src/ricemath_conv-peaks.adb, ada/src/ricemath_conv-peaks.ads, ada/tests/src/part12_tests.adb, ada/tests/src/part12_tests.ads, ada/tests/src/run_tests.adb, docs/worker-notes/demand-feff112bb70e4a4aa1293dececfa36b5.md, go/baseline.go, go/baseline_peaks_test.go, go/peaks.go, go/resample_smoothing_test.go.
wasm done (calls 74-90, tests/baseline_peaks.mjs). next excel then docs/pages/changelog; gate
