# Excel XLL add-in

This package exposes double-precision C functions as `ACTIVITY` worksheet functions
in 64-bit Windows Excel. See [installation, arguments and examples](../docs/excel-xll.md).
Ranges flatten row by row; vector and matrix results spill into one horizontal row.
All model parameters come from the caller.

The UNIFAC derivative functions use the same packed `groups` and `psi` ranges as
`ACTIVITY.UNIFAC_LN_GAMMA`. Arguments are `(groups, psi, t, x)`, with `t` in K.

| Worksheet function | Result |
| --- | --- |
| `ACTIVITY.UNIFAC_LN_GAMMA_DT(groups, psi, t, x)` | n derivatives in 1/K |
| `ACTIVITY.UNIFAC_LN_GAMMA_DN(groups, psi, t, x)` | n*n scaled dimensionless derivatives, row by row |
| `ACTIVITY.UNIFAC_EXCESS_ENTHALPY(groups, psi, t, x)` | Molar excess enthalpy in J/mol |
| `ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DT(groups, psi, t, x)` | n derivatives in 1/K |
| `ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DN(groups, psi, t, x)` | n*n scaled dimensionless derivatives, row by row |
| `ACTIVITY.UNIFAC_DORTMUND_EXCESS_ENTHALPY(groups, psi, t, x)` | Molar excess enthalpy in J/mol |
| `ACTIVITY.UNIFAC_DT_WORK_LEN(g)` | Scratch length for temperature derivatives and enthalpy |
| `ACTIVITY.UNIFAC_DN_WORK_LEN(g)` | Scratch length for composition derivatives |
| `ACTIVITY.VERSION()` | C library version as text |

The work-length functions accept whole subgroup counts from 0 to 2147483647.
Derivative wrappers allocate their own scratch arrays using these C helpers.
Composition derivatives follow the C API: `sum(x) * d(ln gamma_i)/d(x_j)`.

`bubble_pressure` and `dew_pressure` require a native activity-logarithm callback
and context. Worksheet cells cannot supply a C function pointer. These exclusions
are recorded in [language coverage](../docs/language-coverage.md).

The C harness checks registration, error mapping, and array shape, and replays
`tests/data/unifac_derivatives.tsv` using the generated cases. It also compares
work-length and version results directly with the C API. The focused build,
Wine and lint commands are in the [XLL guide](../docs/excel-xll.md#validation).
