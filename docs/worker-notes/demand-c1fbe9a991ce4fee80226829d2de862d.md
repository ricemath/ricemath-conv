Implement the owner-expanded MATLAB error forms and fixture replay.
Read repository rules and the existing gateway, generator, and fixture protocol first.
Add error tests before implementation, preserve one-output calls, then replay every fixture.
Run focused Octave checks and the declared gate; record counts and timings here.
Added error-form tests first; initial native build and failing-test check running. Empty CodeGraph index required direct reads. Gateway throws C errors; changing adapters to pass caller-owned failure detail.
