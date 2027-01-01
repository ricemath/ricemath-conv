# C scalar forms are generated from the shared inventory.
python3 -I tools/gen_capi_number_forms.py --check
# Generation checks never import the package or load its shared library.
python3 -I tools/gen_python_number_forms.py --check
