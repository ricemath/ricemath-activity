step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
step "C number forms: generated examples and conversion edges"
cargo build --offline --locked -j 2 -p ricemath-activity-capi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/number_forms.c target/debug/libricemath_activity_capi.a -ldl -lpthread -lm -o target/capi-number-forms
target/capi-number-forms

step "JavaScript number forms: generated wrappers, examples and coverage"
python3 -I tools/gen_wasm_number_forms.py --check
cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-activity-wasm
mkdir -p target/wasm
cargo run --offline --locked -j 2 --quiet -p ricemath-activity-wasm --example fixture_results -- electrolyte derivatives > target/wasm/number-forms-results.tsv
node wasm/tests/number-forms.mjs target/wasm32-unknown-unknown/release/ricemath_activity_wasm.wasm target/wasm/number-forms-results.tsv
tsc --noEmit --strict --target es2022 --module nodenext wasm/tests/number-forms-types.ts
