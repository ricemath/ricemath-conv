Continue the retained Go mode and replay implementation without changing its scope.
Read the repository plan and provenance, then inspect the three task files.
Resolve the reported formatting failures and verify the focused tests and full gate.
Keep the implementation and acceptance criteria intact; record validation here.
Formatted both reviewed test files. Focused tests passed all 891 fixture rows but exposed an incorrect overlap-add overflow test: its full FFT length already overflowed. Corrected the inputs to exercise multiplication and next-power overflow fallbacks with representable FFT lengths; rerunning validation.
