Plan: add python/tests/test_examples_page.py modeled on test_readme.py; check gate python step; fix wrong blocks; changelog file.
- 2: gate runs whole python/tests via wheel venv (line 630) so new file needs no gate edit. Building capi lib in bg (log /tmp/capi_build.log).
- 2027-01-01T02:41:22Z launcher: no commit for 72 s; 135 s elapsed. Files changed so far: docs/worker-notes/demand-a770217e6ddc41c4867acb2e9abe3dac.md, python/tests/test_examples_page.py.
- 2027-01-01T02:42:23Z launcher: no commit for 60 s; 196 s elapsed. Files changed so far: docs/worker-notes/demand-a770217e6ddc41c4867acb2e9abe3dac.md, python/tests/test_examples_page.py.
- 2027-01-01T02:43:24Z launcher: no commit for 60 s; 257 s elapsed. Files changed so far: docs/worker-notes/demand-a770217e6ddc41c4867acb2e9abe3dac.md, python/tests/test_examples_page.py.
- 3: test passes (2 passed). Next: ruff, changelog, parts.py --write
- Done: test passes, lint clean, changelog added, committed. No gate run (per rules).
