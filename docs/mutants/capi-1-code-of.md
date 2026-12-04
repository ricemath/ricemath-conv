Before this row: 5 mutants not caught; killed by this row: 5; equivalent: 0.

The regression tests are in `capi/tests/mutants_1_code_of.rs`. Both ABI
precisions compare the exported method costs and choices with the core API,
including all three chosen methods, both boolean values, invalid flags, null
output and null detail pointers. They check exact status codes, kind names,
untouched outputs and error detail fields. Synthetic kind codes cover every
kind name with and without parameter-position bytes.

| Location in `capi/src/lib.rs` | Mutation | Regression and reason |
|---|---|---|
| `method_of`, arm `1` | Delete arm | `method_cost_codes` and its f32 counterpart require FFT costs to equal the core result, whereas the deletion rejects method 1. |
| `method_of`, arm `2` | Delete arm | `method_cost_codes` and its f32 counterpart require overlap-add costs to equal the core result, whereas the deletion rejects method 2. |
| `flag_of` | Return `Ok(false)` | Both method-cost tests require the core complex cost for flag 1 and reject invalid flags, which a constant false result cannot do. |
| `code_of` | Return `0` | Both chosen-method tests require FFT code 1 and overlap-add code 2 when the core chooses those methods. |
| `code_of` | Return `1` | Both chosen-method tests require direct code 0 and overlap-add code 2 when the core chooses those methods. |

## Equivalent mutants

None of the five listed survivors is equivalent.

## Timeout

At `capi/src/lib.rs:95`, in `text`, replacing `end -= 1` with `end /= 1`
can make the loop run without a limit: division by 1 never changes `end`,
so an index inside a UTF-8 character remains inside that character forever.
The original loop decrements `end` until a character boundary, with zero
always a boundary, and therefore terminates in at most the initial `end`
iterations. The mutation run reports this mutant as TIMEOUT.
`detail_text_truncates_at_utf8_boundary_and_terminates` checks the complete
field and reason buffers, their final NUL bytes, exact-capacity ASCII text,
overflowing ASCII text and a cut through a multibyte character.
Production code is unchanged; no defect in the original code was found.

## Verification

With cargo-mutants 27.1.0, the required full-file command tested 57 mutants.
Before the new tests it reported 5 missed, 45 caught, 6 unviable and 1 timeout.
With the new tests it reported 0 missed, 50 caught, 6 unviable and 1 timeout.
Revalidation of the existing tests with the same command again tested 57
mutants in three minutes: 0 missed, 50 caught, 6 unviable and 1 timeout.
The timeout is the `text` mutation described above, so the mutation command
returns status 3 even though all five original survivors are caught.
All six regression tests passed together in under 0.01 seconds in the focused
revalidation run, and in 0.01 seconds in the workspace test run.

The full gate revalidation passed the Rust checks (including workspace and no-default-feature
tests), C checks, WebAssembly example, Go lint/race tests/cross builds, and Perl
syntax and critic checks. It then failed the existing perltidy comparison for
`perl/t/20-docs.t` (alignment of `$rest`, `@want` and `@got`), outside this row's
allowed files. That file is unchanged. The first gate attempt also encountered
a read-only staticcheck cache; rerunning with `XDG_CACHE_HOME` and
`GOLANGCI_LINT_CACHE` under `target/` resolved that environment error.
The gate again exited 1 at that comparison and did not reach `GATE GREEN`;
no checks were disabled. Fixing the three alignment differences requires
separate authorization because this row explicitly forbids edits under `perl/`.
The remaining declared Perl runtime test step was checked separately and
reported SKIPPED because `FFI::Platypus=2.00` is not installed.
