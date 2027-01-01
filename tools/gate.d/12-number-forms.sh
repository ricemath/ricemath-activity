step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
step "C number forms: generated examples and conversion edges"
cargo build --offline --locked -j 2 -p ricemath-activity-capi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/number_forms.c target/debug/libricemath_activity_capi.a -ldl -lpthread -lm -o target/capi-number-forms
target/capi-number-forms
