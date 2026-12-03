Plan: add python/tests/test_threads.py, test_example.py, python/examples/example.py, docs/python.md; edit README, CHANGELOG, PLAN.
Why: thread proof and checked user doc for the Python package (row CONV-PYTHON-4).
Done: all files written; test_example passes (3); ruff clean on the new files.
Not run: test_threads.py, because setting RICEMATH_CONV_RESULTS needs an env prefix that is refused here. The gate step that sets it runs it.
Note: test_part1.py has 63 failures before my change (KeyError on expected-bits keys); not touched.
