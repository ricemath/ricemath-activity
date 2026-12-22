# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| Wilson (1964), Renon and Prausnitz (1968), Abrams and Prausnitz (1975), Fredenslund, Jones and Prausnitz (1975), Weidlich and Gmehling (1987) | journal papers | publisher copyright | yes (text, not tables) | the model equations; recalled by the seed author, not read (`read: none`) |
| Hildebrand and Scott (book); Flory (1942), Huggins (1942); Margules (1895); van Laar (1910) | book, papers | publisher copyright | yes (text) | the regular solution, Flory-Huggins, Margules and van Laar forms; recalled, not read |
| Published UNIFAC, Dortmund UNIFAC, NRTL and UNIQUAC parameter tables | any | not checked (plan risk R4-8) | no | not used; all parameters are caller inputs |
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float mirror of the methods in the generator (tolerance factors), random test inputs |
| thermo, chemicals (Python, MIT) | any | MIT | no (this seed) | not read, not run, not installed in the oracle environment |
| Clapeyron.jl, DWSIM, other activity coefficient code | any | various | no | not read, not run |

Values: mpmath 1.4.1 and numpy 2.5.5 (Python 3.14.4) in the oracle environment of the owner. The generator
computes every reference value from the model equations; no value of another library is in the fixtures.
There is no route X: no independent activity coefficient library is in the oracle environment (fluids, ht,
gsw, acoustics, miepython and scipy have no activity models), and nothing may be downloaded.

The Rust code is written new from the model equations of the stub docs. No upstream code is ported.

Statement: the authors did not read, translate or run the source or tests of any activity coefficient
library (GPL or other) while writing this repository, and did not read the cited papers or books in the
seed session. Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

## Citation table

Each model of the crate has one source. The "Read" column tells whether the author read the source text. `none` means that nobody read the source text: the equations were recalled, and the locator is `missing`. This state is the same as in the specification file of each model.

| Model | Spec file | Source | Read | Locator |
|---|---|---|---|---|
| Wilson | `spec/wilson.yaml` | G. M. Wilson (1964), *Vapor-liquid equilibrium. XI. A new expression for the excess free energy of mixing* | none | missing |
| NRTL | `spec/nrtl.yaml` | H. Renon and J. M. Prausnitz (1968), *Local compositions in thermodynamic excess functions for liquid mixtures* | none | missing |
| UNIQUAC | `spec/uniquac.yaml` | D. S. Abrams and J. M. Prausnitz (1975), *Statistical thermodynamics of liquid mixtures: a new expression for the excess Gibbs energy of partly or completely miscible systems* | none | missing |
| Original UNIFAC | `spec/unifac.yaml` | A. Fredenslund, R. L. Jones and J. M. Prausnitz (1975), *Group-contribution estimation of activity coefficients in nonideal liquid mixtures* | none | missing |
| Dortmund UNIFAC | `spec/unifac_dortmund.yaml` | U. Weidlich and J. Gmehling (1987), *A modified UNIFAC model. 1. Prediction of VLE, hE, and gamma infinity* | none | missing |
| Regular solution and Flory-Huggins | `spec/regular.yaml` | J. H. Hildebrand and R. L. Scott, *The Solubility of Nonelectrolytes*; P. J. Flory (1942); M. L. Huggins (1942) | none | missing |
| Margules and van Laar | `spec/binary.yaml` | M. Margules (1895); J. J. van Laar (1910), two-parameter forms | none | missing |
| Modified Raoult law | `spec/vle.yaml` | textbook relation for an ideal vapor and liquid activity coefficients | none | missing |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
