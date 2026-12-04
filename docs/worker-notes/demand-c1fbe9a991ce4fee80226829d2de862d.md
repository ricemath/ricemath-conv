Implement the owner-expanded MATLAB error forms and fixture replay.
Read repository rules and the existing gateway, generator, and fixture protocol first.
Add error tests before implementation, preserve one-output calls, then replay every fixture.
Run focused Octave checks and the declared gate; record counts and timings here.
Added error-form tests first; initial native build and failing-test check running. Empty CodeGraph index required direct reads. Gateway throws C errors; changing adapters to pass caller-owned failure detail.
Confirmed first error test failed before implementation (too many outputs). Added two-output wrappers, caller-owned MEX error detail, Rust Display messages, full replay with dash handling and first-ten difference reporting.
Error tests pass in both forms; representative errors replayed across all 3390 native rows. MATLAB style and metric checks pass. Running complete replay and the full project gate next.
Full replay exposed helper-origin errors (nx/nk versus x/k). Restored helper validation with nonthrowing detail propagation. First gate stopped on Python line lengths introduced by longer signatures; fixing those without lint exceptions.
Replay reduced from 94 differences to 6; invalid-axis and Richardson-Lucy helper validation now follow the native harness. Focused suite takes about 19 seconds, below the minute limit. Full gate is progressing through existing project checks.
