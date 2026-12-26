# Worker notes: CONV-BASELINE-TAKES-A-LONGER-WORK-SLICE

- Plan: baseline_asls already has the fix in HEAD (split_at_mut to need) and tests/baseline_work_slice.rs. Fix the rustfmt diff in that test, run its tests, then check the other functions that split a work slice with an "at least" check (smoothing, volume, uncertainty, peaks, auto) and fix any that panic on a longer slice.
- Gate: do not run whole tools/gate.sh (too slow for this session); run the focused cargo tests and fmt check only.
