# Number forms: the _f32 and _ratio forms of each public function (tools/gen_number_forms.py).
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_forms.py --check
python3 -I tools/gen_wasm_forms.py --check
python3 -I tools/gen_python_forms.py --check
step "Python number types: manifest coverage, dispatch and precision errors"
rustc --edition=2024 --test python/tests/number_forms.rs -o target/python-number-forms
RICEMATH_FLUID_NETWORK_LIB="$PWD/target/release/libricemath_fluid_network_capi.so" target/python-number-forms
