# Number forms: assigned model modules

All 47 functions in the eleven assigned modules have complete lists: 44 numeric functions and three work-size helpers. Existing generic functions provide native `f32` support. Eighteen numeric functions also have generated ratio/integer forms; two return exact fractions.

`margules_gibbs_excess` and `margules_stability` use polynomial expressions with integer constants, so their ratio forms return exact `Fraction` results. Array outputs, transcendental terms, measured constants and piecewise van Laar limits keep the other enabled ratio results in `f64`.

The generator creates unused mutable `f32` test buffers for native generic functions with mutable work or output slices. The task explicitly requires switching off a form when generated code cannot meet compilation checks. These ratio/integer forms are disabled with reasons in their module lists; the generator and plain APIs are unchanged.

| Module | Disabled ratio/integer forms (plain function names) |
|---|---|
| `derivatives_n` | `wilson_ln_gamma_dn` |
| `derivatives_t` | `wilson_ln_gamma_dt`, `wilson_excess_enthalpy`, `nrtl_ln_gamma_dt`, `nrtl_excess_enthalpy`, `uniquac_ln_gamma_dt`, `uniquac_excess_enthalpy` |
| `nrtl` | `nrtl_ln_gamma_dn`, `nrtl_ln_gamma` |
| `regular` | `regular_ln_gamma`, `regular_flory_huggins_ln_gamma`, `regular_ln_gamma_dn`, `regular_flory_huggins_ln_gamma_dn` |
| `unifac` | `unifac_ln_gamma`, `unifac_gibbs_excess` |
| `unifac_derivatives` | `unifac_ln_gamma_dt`, `unifac_excess_enthalpy`, `unifac_dortmund_ln_gamma_dt`, `unifac_dortmund_excess_enthalpy`, `unifac_ln_gamma_dn`, `unifac_dortmund_ln_gamma_dn` |
| `unifac_dortmund` | `unifac_dortmund_ln_gamma`, `unifac_dortmund_gibbs_excess` |
| `uniquac` | `uniquac_ln_gamma`, `uniquac_ln_gamma_dn` |
| `wilson` | `wilson_ln_gamma` |

Missing measured-number forms are marked `uncertain: to do`. Work-size helpers have no real-number forms because their inputs and outputs are counts.

Validation uses the generated unit tests, `tests/number_forms.rs` for rational values and boundary errors, `tests/fn_docs.rs` for list completeness and documentation checks, and the existing fixture and API-bit regressions. The full project gate is reserved for the factory.
