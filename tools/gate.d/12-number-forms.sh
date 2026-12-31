# Number forms: the _f32 and _ratio forms of each public function (tools/gen_number_forms.py).
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_forms.py --check
python3 -I tools/gen_python_forms.py --check
