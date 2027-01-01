# C scalar forms are generated from the shared inventory.
python3 -I tools/gen_capi_number_forms.py --check
# Generation checks never import the package or load its shared library.
python3 -I tools/gen_python_number_forms.py --check
ruff check --config tools/lint/ruff-baseline.toml tools/gen_python_number_forms.py python/pyrmathconv/_number_dispatch.py python/pyrmathconv/_number_forms.py python/tests/test_number_forms.py
python3 -I tools/gen_wasm_number_forms.py --check
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-conv-wasm --target wasm32-unknown-unknown
RICEMATH_CONV_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm" node --test wasm/tests/number_forms.mjs
node wasm/tests/check-types.mjs target/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm
