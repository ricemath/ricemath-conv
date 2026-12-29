I will read the repository instructions and plan, then inspect the five authorized workflow, test, Fortran, and changelog files.
I will update the shared-image CI job, tracked-lock fetch setup, workflow expectations, and Fortran progress filtering within the stated scope.
I will run focused workflow checks and any feasible Fortran check without running the long full gate.
I will report the exact checks and evidence when finished.
The five task files now use the shared image, tracked-lock fetch loop, revised checks, progress filtering, and changelog entry; I’m running focused checks next.
The Node prerequisite suite passed all 89 tests, including workflow order and mocked fetches for both tracked lockfiles; next I’m checking Fortran behavior.
The first direct script invocation lacked executable permission; rerunning it through bash passed the C build and all Fortran checks, including fixture replay and example comparison.
