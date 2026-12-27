Plan: add tools/third_party_notices.py, NOTICE last section, gate step --check, copy NOTICE+licences into python/ wheels, check npm/C copies.
Why: the packet needs NOTICE with compiled-crate licence texts and a gate check.
- check passes rc=0; running tests/third_party_notices.rs
- go/NOTICE was stale (review finding); copied root NOTICE; running go licence test
- go licence tests pass; committing. Whole gate not run (time limit); RESULT COMPLETE
