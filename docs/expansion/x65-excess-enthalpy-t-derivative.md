# X65: excess enthalpy, T-derivatives of ln gamma, composition derivatives

Search of `src/` on 2026-12-15 (by name: `enthalpy`, `d_t`, `dt`, `derivative`, `_dn`).

## Already present

- Composition (mole-amount) derivatives `D_ij = s d(ln gamma_i)/d(N_j)` at `N = x`:
  `nrtl_ln_gamma_dn` (`src/nrtl.rs`), `uniquac_ln_gamma_dn` (`src/uniquac.rs`),
  `regular_ln_gamma_dn` and `regular_flory_huggins_ln_gamma_dn` (`src/regular.rs`).
  Tests: `tests/nrtl_dn.rs`, `tests/uniquac_dn.rs`, `tests/regular_dn.rs`, `tests/binary_dx.rs`.

## Left out, with the reason

- Excess enthalpy `h^E = -R T^2 d(g^E/(R T))/dT`: not built.
- Temperature derivatives `d(ln gamma_i)/dT`: not built.
- Composition derivatives for Wilson, UNIFAC and Dortmund UNIFAC: not built.

Reasons:
1. `PLAN.md` scope cut 3 records that these are not in 0.1 and are "Later".
2. The tests need independent reference values (mpmath). `AGENTS.md` section 2 says a row never
   types a fixture value and never edits `tools/` or `tests/fixtures/`; the oracle
   generator (`tools/oracle/formulas.py`) has no definition for these quantities. The generator
   needs mpmath and numpy, which this offline run does not have. A value without a generator
   would break the fixture rule.
3. The rule on one file set per row (`AGENTS.md` section 3) forbids the edits to `src/lib.rs`,
   `tools/` and `tests/common/` that new public functions need.

## Next step for the owner

A row that first adds the oracle definitions (`tools/oracle/formulas.py`, regenerated fixtures,
MANIFEST) and then the Rust functions. No public function signature was added by this task.

## C and wasm/TypeScript support

Nothing is listed as built, so this part adds no new C ABI (`capi/`) or wasm/TypeScript (`wasm/`) export; the functions under "Already present" are already exported by both.

## Python support (ctypes and pyo3)

Nothing is listed as built under "Left out", so this part adds no Python (ctypes or pyo3) binding; the functions under "Already present" keep the Python support they already have.

## Go support

Nothing is listed as built, so this part adds no new Go (`go/`) function; `go/` already has the functions under "Already present" (`NrtlLnGammaDn`, `UniquacLnGammaDn`, `RegularLnGammaDn`, `RegularFloryHugginsLnGammaDn`).

## MATLAB/Octave and Excel support

Nothing is listed as built, so this part adds no new MATLAB/Octave (`matlab/`) or Excel (`excel/`, `excel-xll/`) function; the functions under "Already present" keep the support they already have.

## Ada and Perl support

Nothing is listed as built, so this part adds no new Ada (`ada/`) function and no new Perl (`perl/`) binding; the functions under "Already present" keep the Ada and Perl support they already have.
