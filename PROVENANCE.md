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
