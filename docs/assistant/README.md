# Assistant catalogue

`functions.json` describes the plain Python functions of `pyrmathactivity`, sorted by name.
Precision and uncertainty forms belong to their base entry. `ACTIVITY.*` aliases are the
spreadsheet custom function names. `questions.tsv` supplies natural-language retrieval cases.

Inputs, units, output meanings and examples follow `python/README.md`, `docs/python.md`,
`docs/pages/functions.md` and the corresponding `spec/` entries. `source` follows the function
register in `docs/bibliography/functions.toml`: a formula work key where present, `definition`
for defined quantities, or `derivation` for derived expressions and equations without a
registered formula work. These labels do not claim that an original publication was read.

Examples use the documented caller-supplied parameters, which are illustrative inputs and
are not a chemical parameter database. Interaction and Groups arguments are JSON objects
of their fields. VLE examples use the ideal-mixture example from the function page: saturation
pressures 20 and 80, liquid fractions 0.25 and 0.75, and bubble pressure 65. The dew example
uses that example's vapour fractions and returns the same pressure and liquid fractions.
`{"model": "ideal"}` denotes a callback that writes zero activity logarithms. Output and
scratch arrays in arguments are initial buffers; replay copies them before each call.
Outputs named `x` or `y` are written into caller buffers; the Python VLE return is the pressure.

Regenerate example results and the identical package resource with:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathactivity --write
```

Run the checker without an option for coverage, example and search validation, or with
`--self-test` to verify missing-entry, wrong-result and failed-search diagnostics. Both
bindings are supported, including compiled functions in installed wheels. The gate runs
both modes with the same C library as the Python step. The installed-wheel test opens the
resource through `importlib.resources.files("pyrmathactivity")` and compares its bytes to
this catalogue. The Rust tests in `tests/bibliography.rs` cover missing entries, search
rankings and example-result failures without requiring a native library during core tests.
