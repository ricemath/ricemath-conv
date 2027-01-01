Plan: add python/tests/test_examples_page.py modeled on test_readme.py; check gate python step; fix wrong blocks; changelog file.
- 2: gate runs whole python/tests via wheel venv (line 630) so new file needs no gate edit. Building capi lib in bg (log /tmp/capi_build.log).
