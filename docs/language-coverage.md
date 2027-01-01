# Language coverage

Each language package has the same functions as the C header. A function that a language cannot have is in the table with the reason. The table is empty when no function is left out.

| language | function | reason |
| --- | --- | --- |
| ada | unifac_dortmund_excess_enthalpy | the name is Ricemath_Activity.Unifac_Derivatives.Dortmund_Excess_Enthalpy |
| ada | unifac_dortmund_gibbs_excess | the name is Ricemath_Activity.Unifac.Dortmund_Gibbs_Excess |
| ada | unifac_dortmund_ln_gamma | the name is Ricemath_Activity.Unifac.Dortmund_Ln_Gamma |
| ada | unifac_dortmund_ln_gamma_dn | the name is Ricemath_Activity.Unifac_Derivatives.Dortmund_Ln_Gamma_Dn |
| ada | unifac_dortmund_ln_gamma_dt | the name is Ricemath_Activity.Unifac_Derivatives.Dortmund_Ln_Gamma_Dt |
| excel | bubble_pressure | The function needs a model callback; an Office.js worksheet cell cannot supply a callback. |
| excel | dew_pressure | The function needs a model callback; an Office.js worksheet cell cannot supply a callback. |
| excel | unifac_dn_work_len | The WebAssembly wrapper allocates derivative scratch internally; worksheet functions accept no caller-owned work buffer. |
| excel | unifac_dt_work_len | The WebAssembly wrapper allocates derivative scratch internally; worksheet functions accept no caller-owned work buffer. |
| excel-xll | bubble_pressure | The C API requires an activity-logarithm callback function pointer and context; worksheet cells cannot supply a native callback. |
| excel-xll | dew_pressure | The C API requires an activity-logarithm callback function pointer and context during iteration; worksheet cells cannot supply a native callback. |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
