start: read AGENTS.md, Cargo.toml include, gate.sh, release-ci.yml; plan edits to include list, gate step, workflow.
edited Cargo.toml include; next: build pkg and test by hand, then gate step + workflow
gate step done and passes (267 tests). next: workflow, cross.toml, capi test, c_char, docs, changelog
workflow+cross.toml done; next: test in capi/tests, docs, changelog
all edits done; stale-binary fix via utime; running lint check, then final
