# Worker notes: CONV-PYTHON-WHEEL-PYRMCONV
Plan: git mv python/ricemath_conv -> python/pyrmconv, fix imports; _native.py load order env, _lib, target/release;
add python/pyproject.toml and python/setup.py (build_py runs cargo, copies lib; platform wheel);
gate.sh wheel step; .github/workflows/wheels.yml with cibuildwheel; docs/README Install lines.
- added pyproject.toml, README.md, .gitignore, py.typed, _native load order
- setup.py uses self.spawn (no subprocess, so no S603); fixed import order; next: gate step
- wrote wheels.yml; gate running in background
