# worker notes
Plan: add capi/build.rs (SONAME / install_name link args), a Linux test in capi/tests/ that reads readelf -d and links a small program, and two steps in .github/workflows/c-release.yml (name check, relocated run).
Then a CHANGELOG.d line and a docs line. Run only the focused test, not the whole gate.
- 18:18 wrote capi/build.rs, capi/tests/soname.rs, workflow steps (name check, relocated run). Next: run soname test + c_release_workflow test.
- 18:18 fixed profile_dir walk-up; rerunning soname test
- 18:19 last: soname, c_release_workflow, release_ci_package, third_party_notices, docs_functions tests pass. Full gate not run (session rule). Stopping.
