# Worker notes: CONV-BASELINE-TAKES-A-LONGER-WORK-SLICE

- Plan: in src/baseline.rs, cut `work` to the needed length after the at_least check, so the split parts are length n.
- Check other functions in src/ that split a work/output slice accepting "at least" a length.
- Add a test in tests/baseline.rs (fails before change) for work of min, min+1, 10*min giving same bits.
- Add a CHANGELOG.md line.
- Run only the focused tests (not the whole gate).
- Done: fix in src/baseline.rs; new tests/baseline_work_slice.rs fails before, passes after; tests/baseline.rs 11+2 pass; CHANGELOG line added.
- Not done: other functions in src/ (auto, exact, smoothing, stream, uncertainty, volume) were only listed by grep, not checked one by one. Gate not run (time limit).
