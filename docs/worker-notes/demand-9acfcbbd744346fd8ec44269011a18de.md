# Worker notes demand-9acfcbbd744346fd8ec44269011a18de
- Goal: fix vulture unused-variable findings and refurb report error in python/pyrmathconv/_functions.py; keep gate green.
- Plan: read _functions.py lines 40-150, remove unused names or use them, run tools/gate.sh.
- Checked: refurb exit 0 on _functions.py; ruff baseline passes; vulture flags only public enum members (Mode/Method/Complex, re-exported in __init__.py) and Python protocol attrs (__name__/__doc__/__signature__). Removing them changes public API, so no code edit. Running gate to confirm.
