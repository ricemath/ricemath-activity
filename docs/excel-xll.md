# Excel XLL

## Install

The XLL is for **64-bit Excel for Windows only**. It is not signed and is not
published. The add-in is never code-signed. The core and
C library are also unpublished. All model and group parameters are caller inputs;
no published parameter database is included.

### Build

Run from the repository root. You need mingw-w64 (`x86_64-w64-mingw32-gcc`) and the Rust
target `x86_64-pc-windows-gnu`. Build the C static library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-activity-capi
```

Then link `excel-xll/src/xll.c` with
`target/x86_64-pc-windows-gnu/release/libricemath_activity_capi.a` and the native
libraries reported by `cargo rustc -- --print native-static-libs`.
The output is `target/xll/ricemath_activity.xll`.
There is no signing step and no certificate placeholder in the build.

### Install and unblock

Do these steps by hand on your computer, in Windows:

1. Copy `ricemath_activity.xll` to a trusted folder that you control. Keep the
   add-in there after installing it, and load only the XLL or Office.js route.
2. The add-in is never signed. For a downloaded file, right-click the XLL,
   choose **Properties**, tick **Unblock** if shown, and click **Apply**, then
   **OK**. Do this before adding the file to Excel.
3. In 64-bit Windows Excel, choose **File > Options > Add-ins**. Select
   **Excel Add-ins** in the Manage list, click **Go**, then **Browse** to the
   XLL. Select it and enable the add-in.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Confirm the
   file's origin before proceeding. Organization policy may still block it;
   contact the policy owner rather than disabling security controls globally.
5. Enter a worksheet function from the table. To unload, clear the add-in's
   checkbox in Excel Add-ins before replacing the file.

## Which route

Use the [Office.js add-in](excel.md) where it is available: Excel on the web,
Mac and Windows. It needs a web server for its runtime and WebAssembly assets.
The XLL runs in Windows desktop Excel without a web server and can be faster on
large sheets because it calls the native C library directly. Both routes use the
same `ACTIVITY.<ID>` worksheet names: **load only one route at a time**.
The XLL does not support Excel on the web, Mac Excel or 32-bit Excel.

## Functions

Enter `=ACTIVITY.<ID>(...)` in a worksheet. The first table lists the plain UDFs (the `_U` functions are in a second table under Uncertainty)
and the double-precision C functions they call. There is no Excel f32 variant.
Ranges flatten in row-major order. Unlike the Office.js route, XLL array results
are **one horizontal row**: n activity logarithms, two binary derivatives, or
n*n composition derivatives flattened in row-major order. Use a spill-capable
Excel version, or select the output row and use Excel's array formula entry.
Energy, stability and work length are scalars. Logarithms, `gE/(R t)`, stability
and scaled composition derivatives are dimensionless. See the [C guide](c-api.md)
for derivative definitions and caller-owned error details.

All numeric inputs must be finite. Mole amounts x are nonnegative, with a finite
positive sum, and are normalized internally; zero entries are allowed. Temperature
t must be positive, in K. Binary x1 is a mole fraction in [0,1]. Van Laar requires
both interaction parameters to be zero or both nonzero with the same sign.
These input checks do not establish physical suitability for a mixture.

Packed interaction ranges (`lambda`, `tau`, `psi`) contain
`n,length(a),a...,length(b),b...,length(e),e...,length(f),f...`.
Each coefficient list is empty (all zero) or contains n*n finite entries with
zero diagonals. Units of a, b, e and f are respectively 1, K, 1 and K^-1.
Wilson supplies ln Lambda, NRTL supplies tau, UNIQUAC supplies ln tau, and UNIFAC
supplies ln psi. For psi the leading dimension is m main groups, not n components.
`{2,0,0,0,0}` is an ideal two-component interaction range.

Packed `groups` contains `n,m,[R],[Q],[main],[nu]`, where `[v]` means
`length(v),v...`. There are g subgroups. R and Q are positive dimensionless
vectors of length g; main contains g whole zero-based indices below m. The nu
range contains n*g nonnegative whole counts, in component-major order; every
component has a group. Counts, lengths and indices must be whole values in
[0,2147483647], with positive model dimensions. No padding or trailing entries
are allowed. The work-length utility also accepts zero counts. Array sizes and
allocation impose further limits.

In the table, `[v]` always means length followed by values. Units of interaction
coefficients follow the packed-range definition above.

| Excel name and arguments | Arguments: units and ranges | C function |
|---|---|---|
| `ACTIVITY.MARGULES_LN_GAMMA(a12, a21, x1)` | **a12**: Dimensionless finite infinite-dilution logarithm of component 1.<br>**a21**: Dimensionless finite infinite-dilution logarithm of component 2.<br>**x1**: Dimensionless finite mole fraction of component 1 in [0, 1]. | `rm_activity_margules_ln_gamma` |
| `ACTIVITY.MARGULES_GIBBS_EXCESS(a12, a21, x1)` | **a12**: Dimensionless finite infinite-dilution logarithm of component 1.<br>**a21**: Dimensionless finite infinite-dilution logarithm of component 2.<br>**x1**: Dimensionless finite mole fraction of component 1 in [0, 1]. | `rm_activity_margules_gibbs_excess` |
| `ACTIVITY.VAN_LAAR_LN_GAMMA(a12, a21, x1)` | **a12**: Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.<br>**a21**: Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.<br>**x1**: Dimensionless finite mole fraction of component 1 in [0, 1]. | `rm_activity_van_laar_ln_gamma` |
| `ACTIVITY.VAN_LAAR_GIBBS_EXCESS(a12, a21, x1)` | **a12**: Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.<br>**a21**: Dimensionless finite logarithm; both parameters zero or nonzero with the same sign.<br>**x1**: Dimensionless finite mole fraction of component 1 in [0, 1]. | `rm_activity_van_laar_gibbs_excess` |
| `ACTIVITY.MARGULES_LN_GAMMA_DX(a12, a21, x1)` | **a12**: Finite dimensionless logarithm.<br>**a21**: Finite dimensionless infinite-dilution logarithm.<br>**x1**: Finite dimensionless mole fraction in [0,1]. | `rm_activity_margules_ln_gamma_dx` |
| `ACTIVITY.MARGULES_STABILITY(a12, a21, x1)` | **a12**: Finite dimensionless logarithm.<br>**a21**: Finite dimensionless infinite-dilution logarithm.<br>**x1**: Finite dimensionless mole fraction in [0,1]. | `rm_activity_margules_stability` |
| `ACTIVITY.VAN_LAAR_LN_GAMMA_DX(a12, a21, x1)` | **a12**: Finite dimensionless logarithm.<br>**a21**: Finite dimensionless logarithm; van Laar parameters both zero or same nonzero sign.<br>**x1**: Finite dimensionless mole fraction in [0,1]. | `rm_activity_van_laar_ln_gamma_dx` |
| `ACTIVITY.VAN_LAAR_STABILITY(a12, a21, x1)` | **a12**: Finite dimensionless logarithm.<br>**a21**: Finite dimensionless logarithm; van Laar parameters both zero or same nonzero sign.<br>**x1**: Finite dimensionless mole fraction in [0,1]. | `rm_activity_van_laar_stability` |
| `ACTIVITY.NRTL_LN_GAMMA_DN(tau, alpha, t, x)` | **tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**alpha**: Finite nonnegative dimensionless n*n entries, row-major.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_nrtl_ln_gamma_dn` |
| `ACTIVITY.NRTL_LN_GAMMA(tau, alpha, t, x)` | **tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**alpha**: Finite nonnegative dimensionless n*n entries, row-major.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_nrtl_ln_gamma` |
| `ACTIVITY.NRTL_GIBBS_EXCESS(tau, alpha, t, x)` | **tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**alpha**: Finite nonnegative dimensionless n*n entries, row-major.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_nrtl_gibbs_excess` |
| `ACTIVITY.REGULAR_LN_GAMMA(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_regular_ln_gamma` |
| `ACTIVITY.REGULAR_GIBBS_EXCESS(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_regular_gibbs_excess` |
| `ACTIVITY.REGULAR_FLORY_HUGGINS_LN_GAMMA(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_regular_flory_huggins_ln_gamma` |
| `ACTIVITY.REGULAR_FLORY_HUGGINS_GIBBS_EXCESS(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_regular_flory_huggins_gibbs_excess` |
| `ACTIVITY.REGULAR_LN_GAMMA_DN(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_regular_ln_gamma_dn` |
| `ACTIVITY.REGULAR_FLORY_HUGGINS_LN_GAMMA_DN(v, delta, t, x)` | **v**: Finite positive molar volumes, m^3/mol, n entries.<br>**delta**: Finite nonnegative solubility parameters, Pa^(1/2), n entries.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_regular_flory_huggins_ln_gamma_dn` |
| `ACTIVITY.UNIFAC_WORK_LEN(n, g)` | **n**: Whole component count in [0,2147483647], dimensionless.<br>**g**: Whole subgroup count in [0,2147483647], dimensionless. | `rm_activity_unifac_work_len` |
| `ACTIVITY.UNIFAC_LN_GAMMA(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_unifac_ln_gamma` |
| `ACTIVITY.UNIFAC_GIBBS_EXCESS(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_unifac_gibbs_excess` |
| `ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_unifac_dortmund_ln_gamma` |
| `ACTIVITY.UNIFAC_DORTMUND_GIBBS_EXCESS(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_unifac_dortmund_gibbs_excess` |
| `ACTIVITY.UNIQUAC_LN_GAMMA(r, q, tau, t, x)` | **r**: Finite positive dimensionless volume parameters, n entries.<br>**q**: Finite positive dimensionless area parameters, n entries.<br>**tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_uniquac_ln_gamma` |
| `ACTIVITY.UNIQUAC_LN_GAMMA_DN(r, q, tau, t, x)` | **r**: Finite positive dimensionless volume parameters, n entries.<br>**q**: Finite positive dimensionless area parameters, n entries.<br>**tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_uniquac_ln_gamma_dn` |
| `ACTIVITY.UNIQUAC_GIBBS_EXCESS(r, q, tau, t, x)` | **r**: Finite positive dimensionless volume parameters, n entries.<br>**q**: Finite positive dimensionless area parameters, n entries.<br>**tau**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: au Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_uniquac_gibbs_excess` |
| `ACTIVITY.WILSON_LN_GAMMA(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_wilson_ln_gamma` |
| `ACTIVITY.WILSON_GIBBS_EXCESS(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. | `rm_activity_wilson_gibbs_excess` |
| `ACTIVITY.WILSON_LN_GAMMA_DN(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.<br>**Result**: Row-major n by n matrix of ln gamma derivatives with respect to mole amount, as a 1 by n*n array. An invalid input gives #NUM!. | `rm_activity_wilson_ln_gamma_dn` |
| `ACTIVITY.WILSON_LN_GAMMA_DT(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.<br>**Result**: Row of n derivatives of ln gamma with respect to t, in 1/K. An invalid input gives #NUM!. | `rm_activity_wilson_ln_gamma_dt` |
| `ACTIVITY.WILSON_EXCESS_ENTHALPY(lambda, t, x)` | **lambda**: Packed positive whole n,[a],[b],[e],[f]; finite zero-diagonal coefficients in 1,K,1,1/K; [v]=length,v.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally.<br>**Result**: One number: molar excess enthalpy in J/mol. An invalid input gives #NUM!. | `rm_activity_wilson_excess_enthalpy` |
| `ACTIVITY.NRTL_LN_GAMMA_DT(tau, alpha, alpha_dt, t, x)` | **tau**: Packed interaction n,[a],[b],[e],[f], as for NRTL_LN_GAMMA.<br>**alpha**: Finite nonnegative dimensionless n*n entries, row-major.<br>**alpha_dt**: Derivative of alpha with respect to t, 1/K, n*n entries, row-major.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum.<br>**Result**: Row of n derivatives of ln gamma with respect to t, in 1/K. An invalid input gives #NUM!. | `rm_activity_nrtl_ln_gamma_dt` |
| `ACTIVITY.NRTL_EXCESS_ENTHALPY(tau, alpha, alpha_dt, t, x)` | **tau**: Packed interaction n,[a],[b],[e],[f], as for NRTL_LN_GAMMA.<br>**alpha**: Finite nonnegative dimensionless n*n entries, row-major.<br>**alpha_dt**: Derivative of alpha with respect to t, 1/K, n*n entries, row-major.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum.<br>**Result**: One number: molar excess enthalpy in J/mol. An invalid input gives #NUM!. | `rm_activity_nrtl_excess_enthalpy` |
| `ACTIVITY.UNIQUAC_LN_GAMMA_DT(r, q, tau, t, x)` | **r**: Finite positive volume parameters, n entries.<br>**q**: Finite positive surface parameters, n entries.<br>**tau**: Packed interaction n,[a],[b],[e],[f].<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum.<br>**Result**: Row of n derivatives of ln gamma with respect to t, in 1/K. An invalid input gives #NUM!. | `rm_activity_uniquac_ln_gamma_dt` |
| `ACTIVITY.UNIQUAC_EXCESS_ENTHALPY(r, q, tau, t, x)` | **r**: Finite positive volume parameters, n entries.<br>**q**: Finite positive surface parameters, n entries.<br>**tau**: Packed interaction n,[a],[b],[e],[f].<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum.<br>**Result**: One number: molar excess enthalpy in J/mol. An invalid input gives #NUM!. | `rm_activity_uniquac_excess_enthalpy` |
| `ACTIVITY.DHLL_LN_GAMMA(a, z_plus, z_minus, ionic_strength)` | **a**: slope in (kg/mol)^(1/2).<br>**z_plus, z_minus**: positive whole charge numbers.<br>**ionic_strength**: mol/kg, nonnegative. | `rm_activity_dhll_ln_gamma` |
| `ACTIVITY.EDH_LN_GAMMA(a, ba, z_plus, z_minus, ionic_strength)` | **a**: slope in (kg/mol)^(1/2).<br>**z_plus, z_minus**: positive whole charge numbers.<br>**ionic_strength**: mol/kg, nonnegative.<br>**ba**: (kg/mol)^(1/2), nonnegative. | `rm_activity_edh_ln_gamma` |
| `ACTIVITY.DAVIES_LN_GAMMA(a, z_plus, z_minus, ionic_strength)` | **a**: slope in (kg/mol)^(1/2).<br>**z_plus, z_minus**: positive whole charge numbers.<br>**ionic_strength**: mol/kg, nonnegative. | `rm_activity_davies_ln_gamma` |
| `ACTIVITY.PITZER_LN_GAMMA(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)` | **a_phi, beta0, beta1, c_phi, alpha**: Pitzer parameters.<br>**z_m, z_x, nu_m, nu_x**: positive whole charges and ion counts.<br>**molality**: mol/kg, nonnegative. | `rm_activity_pitzer_ln_gamma` |
| `ACTIVITY.PITZER_OSMOTIC_COEFFICIENT(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality)` | **a_phi, beta0, beta1, c_phi, alpha**: Pitzer parameters.<br>**z_m, z_x, nu_m, nu_x**: positive whole charges and ion counts.<br>**molality**: mol/kg, nonnegative. | `rm_activity_pitzer_osmotic_coefficient` |
| `ACTIVITY.UNIFAC_LN_GAMMA_DT(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. Derivative in 1/K. | `rm_activity_unifac_ln_gamma_dt` |
| `ACTIVITY.UNIFAC_LN_GAMMA_DN(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. Scaled dimensionless composition derivatives, n*n entries in row-major order. | `rm_activity_unifac_ln_gamma_dn` |
| `ACTIVITY.UNIFAC_EXCESS_ENTHALPY(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. Molar excess enthalpy in J/mol. | `rm_activity_unifac_excess_enthalpy` |
| `ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DT(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. Derivative in 1/K. | `rm_activity_unifac_dortmund_ln_gamma_dt` |
| `ACTIVITY.UNIFAC_DORTMUND_LN_GAMMA_DN(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. Scaled dimensionless composition derivatives, n*n entries in row-major order. | `rm_activity_unifac_dortmund_ln_gamma_dn` |
| `ACTIVITY.UNIFAC_DORTMUND_EXCESS_ENTHALPY(groups, psi, t, x)` | **groups**: Packed positive whole n,m,[R],[Q],[main],[nu]; [v]=length,v; positive R,Q; whole main<m and counts.<br>**psi**: Packed m,[a],[b],[e],[f] for ln psi; [v]=length,v; finite zero-diagonal coefficients in 1,K,1,1/K.<br>**t**: Finite positive temperature in K.<br>**x**: Finite nonnegative mole amounts, n entries, finite positive sum; normalized internally. Molar excess enthalpy in J/mol. | `rm_activity_unifac_dortmund_excess_enthalpy` |
| `ACTIVITY.UNIFAC_DT_WORK_LEN(g)` | **g**: Whole subgroup count in [0,2147483647], dimensionless. Returns the derivative scratch length. | `rm_activity_unifac_dt_work_len` |
| `ACTIVITY.UNIFAC_DN_WORK_LEN(g)` | **g**: Whole subgroup count in [0,2147483647], dimensionless. Returns the derivative scratch length. | `rm_activity_unifac_dn_work_len` |
| `ACTIVITY.VERSION()` | No arguments. Returns the C library version as text. | `rm_activity_version` |

The C status-kind enum numbers are: success 0, invalid input 1, no value 2,
not converged 3, null pointer 4 and panic 5. They are status kinds, not worksheet
arguments. Packed main-group indices are zero-based. Excel cell errors use the
ABI codes 36 (`#NUM!`) and 15 (`#VALUE!`); worksheet formulas display the names.
The functions `bubble_pressure` and `dew_pressure` have no worksheet UDF. They take a callback that returns activity logarithms; a worksheet formula cannot supply it, and an error in a callback must not cross the C call.

## Uncertainty

The plain formulas above do not change. When an input is a measurement with a standard deviation, use the formula with `_U` at the end. The same name cannot take a number with an uncertainty, because one cell holds one number. So each `_U` formula is a separate function.

A `_U` formula takes the inputs in the same order as the plain formula, then one standard deviation for each real input in the same order. Whole-number inputs (charges and counts) are exact and have no standard deviation. An empty standard deviation cell counts as 0. The result has one row for each output, and each row has three cells: value, std_dev, note.

Plain formula and `_U` formula side by side:

```text
=ACTIVITY.MARGULES_GIBBS_EXCESS(1.3,0.7,0.35)
=ACTIVITY.MARGULES_GIBBS_EXCESS_U(1.3,0.7,0.35,0.05,0.05,0.01)
```

The first formula gives `0.247975000000`. The second formula gives the same value, the standard deviation `0.00861086033013` and an empty note. Existing formulas do not change.

The note cell holds the `near_limit` warning as text when an input, plus or minus 2 standard deviations, leaves its range. An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell. A standard deviation that is negative, infinite or not a number gives the error of a bad input.

The same rows come from the add-in. Functions that take ranges and the callback functions have no `_U` form.

### The `_U` functions

| Excel name and arguments | Arguments: units and ranges | C function |
|---|---|---|
| `ACTIVITY.MARGULES_LN_GAMMA_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_margules_ln_gamma_u` |
| `ACTIVITY.MARGULES_GIBBS_EXCESS_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_margules_gibbs_excess_u` |
| `ACTIVITY.VAN_LAAR_LN_GAMMA_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_van_laar_ln_gamma_u` |
| `ACTIVITY.VAN_LAAR_GIBBS_EXCESS_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_van_laar_gibbs_excess_u` |
| `ACTIVITY.MARGULES_LN_GAMMA_DX_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_margules_ln_gamma_dx_u` |
| `ACTIVITY.MARGULES_STABILITY_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_margules_stability_u` |
| `ACTIVITY.VAN_LAAR_LN_GAMMA_DX_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_van_laar_ln_gamma_dx_u` |
| `ACTIVITY.VAN_LAAR_STABILITY_U(a12, a21, x1, a12_sd, a21_sd, x1_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_van_laar_stability_u` |
| `ACTIVITY.DHLL_LN_GAMMA_U(a, z_plus, z_minus, ionic_strength, a_sd, ionic_strength_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_dhll_ln_gamma_u` |
| `ACTIVITY.EDH_LN_GAMMA_U(a, ba, z_plus, z_minus, ionic_strength, a_sd, ba_sd, ionic_strength_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_edh_ln_gamma_u` |
| `ACTIVITY.DAVIES_LN_GAMMA_U(a, z_plus, z_minus, ionic_strength, a_sd, ionic_strength_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_davies_ln_gamma_u` |
| `ACTIVITY.PITZER_LN_GAMMA_U(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality, a_phi_sd, beta0_sd, beta1_sd, c_phi_sd, alpha_sd, molality_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_pitzer_ln_gamma_u` |
| `ACTIVITY.PITZER_OSMOTIC_COEFFICIENT_U(a_phi, beta0, beta1, c_phi, alpha, z_m, z_x, nu_m, nu_x, molality, a_phi_sd, beta0_sd, beta1_sd, c_phi_sd, alpha_sd, molality_sd)` | Inputs as in the plain function, then one standard deviation for each real input in the same order, in the unit of that input; an empty cell counts as 0. | `rm_activity_pitzer_osmotic_coefficient_u` |

## Errors

| Condition | Excel result |
|---|---|
| Invalid input, including malformed packed ranges, nonnumeric range cells, failed coercion, nonfinite or out-of-range inputs | `#NUM!` |
| No finite value, including intermediate or result overflow | `#NUM!` |
| Other C status kinds, including not converged, null pointer and panic | `#VALUE!` |
| Failure to allocate result storage | `#VALUE!` |

The low byte of a C status selects the error kind. XLL calls discard C error
details and return a cell error without a detailed hover message. See the C API
when a caller needs the parameter and reason fields.

## The declarations

`excel-xll/src/xll_abi.h` contains our own declarations written from public
Microsoft Excel C API reference facts for interoperability. No Microsoft SDK
file is in the tree, fetched by the build, read or copied for these declarations.
The declarations are project code under the repository's MIT OR Apache-2.0
licence; this does not redistribute or relicense Microsoft's SDK or reference
text. The provenance record describes this source choice.

The header implements the subset of XLOPER12 needed here and asserts its Win64
size (32 bytes) and type-tag offset (24 bytes). These compile-time size checks
pin the layout; the harness checks registration, callback metadata and returned
values. They do not establish support for another platform or word size.

## Example

Use these invented inputs, not published mixture parameters. Set `lambda` to
`{2,0,0,0,0}`, `x` to `{3,7}`, `v` to `{0.0001,0.0001}` m^3/mol, and `delta` to
`{10000,20000}` Pa^(1/2). Temperature is 300 K. The harness formats numerical
results with `%.12g` (12 significant digits, with trailing zeros omitted).
The final call uses an invalid mole fraction and returns `#NUM!`.

<!-- expected output of the XLL harness example -->
```text
ACTIVITY.MARGULES_GIBBS_EXCESS(0.7,1.3,0.37) = 0.2149182
ACTIVITY.WILSON_GIBBS_EXCESS(lambda,300,x) = -0
ACTIVITY.REGULAR_GIBBS_EXCESS(v,delta,300,x) = 0.841906485299
ACTIVITY.MARGULES_GIBBS_EXCESS(0.7,1.3,-1) = #NUM!
```

## Technical notes

### Build and gate

Prerequisites for the XLL steps are mingw-w64 and the Rust target above. Wine is needed
for the runtime harness. The project gate builds and checks all bindings:

```sh
nice -n 10 tools/gate.sh
```

Its XLL steps build the C static library and link the XLL as shown in Install. The test executable is
`target/xll/harness.exe`. A successful gate ends with `GATE GREEN`. Missing
cross tools or the Rust target skip the XLL steps; missing Wine skips runtime
validation. Check those steps before treating a gate run as XLL validation.

### Lint and tests

The cross build uses GCC C11, `-O2 -static-libgcc`, and these checks:

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

The gate runs clang-tidy with `excel-xll/.clang-tidy`, the Windows GNU target
and MinGW system headers. It runs cppcheck with `--platform=win64`, C11,
`--enable=warning,style,performance,portability`, `--error-exitcode=1` and
`--inline-suppr`. Both inspect the XLL and harness; included replay and document
checks are part of the harness translation unit. If a lint exception is needed,
use only `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`.

The Wine harness supplies the Excel callback, checks successful and rejected
registration, exercises lifecycle exports and replays every applicable f64 fixture
through exported UDFs. `fixture_results` generates the wire results from the Rust
core; no fixture is edited. `excel-xll/tests/docs.c` checks that every registered
Excel ID has exactly one function table row and compares the example below with
results from three exported UDFs in different modules and an invalid-input call.
It prints the first differing example line and fails on missing documents,
missing markers, missing IDs or changed example output.

After the cross build, the gate's replay commands are:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-activity-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_activity.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated Wine prefix is `target/xll/wine`. DLL overrides disable mscoree and
mshtml so the harness does not require the Mono or HTML runtimes. This harness
checks the ABI under Wine.
