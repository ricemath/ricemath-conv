# Worker notes: CONV-BASELINE-TAKES-A-LONGER-WORK-SLICE

- Found the gate red: clippy pedantic rejected two casts in tests/baseline_work_slice.rs (usize to f64, f64 to f32).
- Fix: checked conversions (f64::from(u32), f32::from(u16)) and a separate f32 signal generator. No #[allow].
- src/baseline.rs fix (split_at_mut(need)) was already on the branch from commit 75170db7; CHANGELOG line already present.
- Ran clippy on the test target (clean) and the baseline and baseline_work_slice tests (13 passed). Did not run the whole gate (time limit).
