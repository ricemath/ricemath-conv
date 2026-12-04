I will inspect the plan, provenance, and current XLL implementation before editing.
I will add the required UDF and fixture replay coverage within the authorized file scope.
I will run focused XLL checks and the repository gate, and record any unavailable checks.
The launcher owns commits; I will leave reviewed changes on disk.
The included earlier commit already implements all 31 UDF rows and replay; I am verifying it and the reported suspicious-include lint failure.
The Windows Rust target is absent, so the gate will skip wine; standalone clang-tidy is running to reproduce the reported failure before the fix.
Added the owner-authorized include exception and exact baseline count. GCC and cppcheck checks are running; standalone clang-tidy exposed a macro-location crash in cert-dcl16-c.
MinGW GCC strict syntax checks and cppcheck both pass. The repository gate has reached Rust tests; I am rerunning clang-tidy against stable files to check the crash.
Full standalone clang-tidy now passes on stable files; the earlier crash occurred during concurrent source editing. I am checking the unsuppressed include in a temporary copy to prove the regression.
Regression confirmed: the unsuppressed temporary harness fails with bugprone-suspicious-include; the fixed harness passes the full configured clang-tidy checks. Gate Rust tests are passing so far.
