I will compare the current C# page and strict page checker with their intended generated content.
I will reuse canonical plain-language text and C# signatures already present in repository sources.
I will add focused checker coverage for a missing marker and run only relevant checks.
- 2027-01-01T11:59:21Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-486bfcecd4ca4e8a8ec01863854b2fb5.md.
- 2027-01-01T12:00:22Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-486bfcecd4ca4e8a8ec01863854b2fb5.md.
The first page pass exposed an existing truncated convolveAuto section and many missing entries; the canonical guide and C# declarations supply the source material.
I am rebuilding the function section from those repository sources so calls use actual C# declarations and absent Rust-only members are named explicitly.
- 2027-01-01T12:02:54Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: csharp/README.md, docs/worker-notes/demand-486bfcecd4ca4e8a8ec01863854b2fb5.md.
The page checks, user-text checks, parts check, and diff whitespace check pass; basics still reports one unrelated pre-existing README bibliography link.
I did not run the whole gate because the session instructions forbid it and its recent duration exceeds the run budget; the factory will run it after this work.
