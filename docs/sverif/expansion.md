# Activity expansion after release 0.1

This is a proposal, not a change to PLAN.md or an authorization to implement it.
Inputs: PLAN.md (scope cuts, G1–G8, Later), PROVENANCE.md, all twelve
spec/*.yaml files, src/lib.rs exports, src/interaction.rs module documentation,
src/vle.rs module documentation, and docs/sverif/dod.md (especially D1.18,
D5.1–D5.18 and D7). No reference values or parameter tables are added. The session-required worker
note is the sole additional deliverable outside docs/sverif/.

SKIPPED: external downloads, upstream module inventories, papers/books and pinned
mpmath/numpy documentation. Network access is prohibited in this session; no
request was attempted. PROVENANCE.md also forbids reading/running other activity
libraries. Its thermo/chemicals entry says version `any`, not a pinned release;
MIT is recorded there, but neither API coverage nor data rights are verified.
No proposal below claims an upstream function exists. Reasons use repository
model topics or an explicitly proposed use case, not measured demand.

Source keys below are evidence pointers, not new source approvals:

- W: spec/wilson.yaml and src/interaction.rs; Wilson (1964), publisher copyright.
- R: spec/regular.yaml; Hildebrand and Scott, Flory (1942), Huggins (1942), publisher copyright.
- B: spec/binary.yaml and spec/binary_dx.yaml; Margules (1895), van Laar (1910), publisher copyright.
- N: spec/nrtl.yaml and spec/nrtl_dn.yaml; Renon and Prausnitz (1968), publisher copyright.
- U: spec/unifac.yaml and spec/unifac_dortmund.yaml; Fredenslund, Jones and
  Prausnitz (1975), Weidlich and Gmehling (1987), publisher copyright.
- V: spec/vle.yaml and src/vle.rs; recalled modified Raoult relation, external
  source/locator missing, rights unverified; no new external text was read.
- L: PLAN.md, Scope cuts 1, 3, 4 and Later; scope evidence only, not a licensed
  scientific source for an absent model. Such proposals need approved research.

Papers/books above were not read: their citations retain `read: none`, locator
`missing`. Repository pointers were read directly. Publisher copyright permits
no assumption of code or table redistribution. No code is ported. All data remain
caller inputs; published table rights need an owner check independently of any
software licence. O uses mpmath 1.4.1 (BSD-3-Clause), with numpy 2.5.5
(BSD-3-Clause) for tolerance mirrors, as recorded in PROVENANCE.md. S is the
independent high-precision check used by the existing specs. X is unavailable;
it would require owner authorization and a pinned, permitted implementation.

Every signature below is a Rust sketch: `T: Float`, `I = Interaction<'_, T>`,
`G = Groups<'_, T>`, `E = Error`. Closure callbacks are fallible and write into caller outputs; precise callback
bounds for unselected solver ideas await their API decision. Selected drafts
expand the numerical and workspace contracts. No new public type is approved here.
O/S never call the crate under test; P checks identities and metamorphic cases.
New generator work needs a separately authorized oracle row: this row cannot
change tools, fixtures or tests/common. Fixtures are generated, never typed.

Sizes count medium implementation rows, each capped at 40 minutes of writing
plus separate tests. `+D` means C +1m, wasm +1m, Go pure +1m, Go cgo +1m,
ctypes +1m, and pyo3 +1m conditional on an owner-approved public surface
(minimum five binding rows, six with pyo3). Each includes specs/docs, error and
both-precision checks; callbacks/new types may double the relevant binding row.
The core estimate includes its spec, independent oracle/mirror and generated
fixtures (usually a second row because protected paths need separate ownership).
Do not equate one core function with completion across bindings. D5 makes
absent/open binding work explicit, rather than silently requiring it. Perl,
MATLAB and Excel surfaces need a separate owner decision before a done bar is set.

| ID / kind | Name and Rust signature sketch | Why a user wants it; reason source | Source and licence / data terms | Oracle route | Size | Needs |
|---|---|---|---|---|---|---|
| C1 Convenience | `wilson_energy_coefficients(v: &[T], energy: &[T], a: &mut [T], b: &mut [T]) -> Result<(), E>` | Accept volumes and J/mol energies instead of hand-building ln-Lambda coefficients; W, physical-input mapping. | W; caller energies/volumes, no bundled data. | O conversion; S physical Lambda; P unit/ideal invariants. | 2m +D | Fix energy orientation and coefficient rounding; no new dependency. |
| C2 Convenience | `regular_ln_gamma_from_volume_amounts(v: &[T], delta: &[T], t: T, phi: &[T], out: &mut [T]) -> Result<(), E>` | Use volume amounts directly when preparing mixtures by volume; R, volume-fraction mean topic. | R; caller geometry and delta. | O direct volume mean; S Gibbs derivative after conversion; P mole/volume equivalence. | 2m +D | State additive-volume assumption; no density database or unit tool. |
| C3 Convenience | `margules_ln_gamma_batch(a12: T, a21: T, x1: &[T], out: &mut [T]) -> Result<(), E>` | Evaluate a composition sweep without repeated boundary calls; B, proposed diagram/fit use. | B; caller coefficients. | O independent per-point polynomial; S Gibbs derivative; P scalar/batch agreement. | 2m +D | Flat point-major layout, empty-batch and error rules; no SIMD promise. |
| S1 Sibling | `wilson_ln_gamma_dn(lambda: &I, t: T, x: &[T], work: &mut [f64], out: &mut [T]) -> Result<(), E>` | Complete the scaled composition-matrix interface already available for NRTL/UNIQUAC/regular; W and spec/nrtl_dn.yaml. | W; caller interactions. | O differentiated Wilson; S activity differences; P symmetry/null sums. | 2m +D | New workspace constant; root export in separate row. |
| S2 Sibling | `nrtl_ln_gamma_dt(tau: &I, alpha: &[T], t: T, x: &[T], work: &mut [f64], out: &mut [T]) -> Result<(), E>` | Supply temperature slopes for caloric calculations without finite differences in application code; N and L thermal topic. | N; caller temperature coefficients, fixed alpha. | O chain rule; S temperature differences; P zero-slope limit. | 2m +D | Fix constant-alpha and fixed-composition contract; workspace. |
| S3 Sibling | `nrtl_enthalpy_excess(tau: &I, alpha: &[T], t: T, x: &[T], work: &mut [f64]) -> Result<T, E>` | Obtain molar excess heat in J/mol for energy balances; L excess-enthalpy topic and N. | N/L; thermodynamic identity source needs approval/read; no caloric data. | O Gibbs temperature derivative; S independent high-precision difference; P weighted partial enthalpies. | 2m +D | S2 or separate direct derivative; approve identity and units first. |
| S4 Sibling | `unifac_ln_gamma_dn(groups: &G, psi: &I, t: T, x: &[T], work: &mut [f64], out: &mut [T]) -> Result<(), E>` | Extend stability inputs to group-contribution models; U and L composition topic. | U; caller groups only, table rights unchecked. | O differentiated group expressions; S activity differences; P symmetry/null sums. | 2m original + 2m Dortmund +D each | Two model rows, workspace overflow checks and zero-group limits. |
| S5 Sibling | `stability_quadratic(x: &[T], dn: &[T], direction: &[T]) -> Result<T, E>` | Evaluate a local tangent curvature from existing derivative matrices; L stability topic, spec/nrtl_dn.yaml. | L/N; general stability source/rights not yet checked; caller matrix. | O constrained Hessian; S mixing-Gibbs difference; P permutation/sign limits. | 2m +D | Define tangent basis and boundary treatment; no global-stability claim. |
| S6 Sibling | `binary_lle<T, F>(t: T, guess: [T; 2], ln_gamma: F, work: &mut [T]) -> Result<[T; 2], E>` | Find two coexisting liquid compositions from caller activity models; L liquid-liquid topic. | L/N; solver reference/rights not checked, caller model. | O high-precision coexistence solve; S tangent equality; P balance/residuals. | At least 4m +D | Split residual/bracketing/solver/oracle rows; convergence and trivial-root policy. |
| S7 Sibling | `interaction_extended<T>(n: usize, c: [&[T]; 6]) -> Result<ExtendedInteraction<'_, T>, E>` | Represent temperature forms containing squared and inverse-squared terms; L cut 4. | L and src/interaction.rs; new form source not read, caller coefficients. | O six-term evaluation; S derivatives; P reduction to G5. | At least 4m +D | New borrowed type, model integration rows and ABI review; preserve Interaction. |
| S8 Sibling | `unifac_lyngby_ln_gamma(groups: &G, psi: &I, t: T, x: &[T], work: &mut [f64], out: &mut [T]) -> Result<(), E>` | Support the other named UNIFAC variant when requested; L cut 3. | L only; variant paper and parameter terms not checked. | O new formula; S Gibbs derivative; P limits; X unavailable. | At least 4m +D | Owner-approved source/licence record, model and group conventions; no borrowed tables. |
| S9 Sibling | `psrk_mixing<T>(groups: &G, psi: &I, t: T, x: &[T], eos: &[T], out: &mut [T]) -> Result<(), E>` | Couple group activity predictions to an EOS mixing rule; L PSRK exclusion. | L only; PSRK source and data rights unverified. | O coupled reference; S thermodynamic derivatives; P reduction limits. | At least 6m +D | Joint cubic-EOS ownership/API and approved research; no new crate dependency now. |
| S10 Sibling | `electrolyte_ln_gamma<T>(charges: &[i32], molality: &[T], t: T, solvent: &[T], out: &mut [T]) -> Result<(), E>` | Address charged-solute activities outside neutral-mixture models; L electrolyte exclusion. | L only; model/source and parameter rights undecided. | O chosen model; S chemical-potential consistency; P neutrality/dilution. | At least 6m +D | Choose model, standard state and solvent properties; separate catalog ownership decision. |
| S11 Sibling | `lookup_interaction<'a, T>(ids: &[u32], t: T, out: &'a mut [T]) -> Result<(), E>` | Remove manual parameter transcription when redistribution is legal; L cut 1. | Published UNIFAC/Dortmund/NRTL/UNIQUAC tables: licence NOT checked, may not read. | O generated provenance checks; P lookup orientation; X only if authorized. | At least 4m per licensed dataset +D | Blocked on owner rights check and approved dataset/version; no values obtained here. |
| A1 Adjacent | `bubble_temperature<T, F>(p: T, bracket: [T; 2], x: &[T], equilibrium: F, work: &mut [T], y: &mut [T]) -> Result<T, E>` | Invert bubble pressure when pressure is the controlled variable; V, proposed process use. | V/L; root-solver source not checked; caller psat/model callbacks. | O bracketed high-precision root; S pressure substitution; P ideal limits. | At least 3m +D | THERMO-7 owns equilibrium; saturation-pressure/property crate owns psat, shelf ID unavailable; bracket/callback policy. |
| A2 Adjacent | `gamma_phi_residual<T>(p: T, psat: &[T], ln_gamma: &[T], ln_phi: &[T], x: &[T], y: &[T], out: &mut [T]) -> Result<(), E>` | Use a nonideal vapor with the liquid model; L gamma-phi exclusion and V. | L/V; fugacity/pressure-correction reference not checked; caller data. | O equilibrium residual; S ideal-vapor reduction; P pressure units. | At least 4m +D | Cubic-EOS catalog crate owns vapor phi (shelf ID unavailable); agree standard states and correction policy. |
| A3 Adjacent | `fit_margules<T>(x1: &[T], observed_ln_gamma: &[T], weights: &[T]) -> Result<[T; 2], E>` | Estimate caller parameters from experimental activity values; B, proposed calibration use. | B; regression reference not checked; observations retain their own source terms. | O high-precision least squares; S residual normal equations; P synthetic recovery. | At least 3m +D | Regression/optimization catalog crate should own fit solver (shelf ID unavailable); conditioning and weights policy. |

Sibling exclusions remain decisions, not omissions to repair silently. PLAN.md cut
3 excluded temperature derivatives, enthalpy, composition/stability, LLE,
electrolytes, Lyngby/PSRK and gamma-phi to bound 0.1; that release reason still
holds. Existing binary_dx, nrtl_dn, regular_dn and uniquac_dn specs show only
partial completion of the composition/stability topic. S1/S4/S5 cover its gaps.
S7 preserves cut 4's shared four-term form until a new type is authorized. S11's
licensing reason still holds in full. Binding/calculator/unit items in Later
are delivery/integration work, not evidence of missing scientific functions.
Adjacent shelf IDs cannot be confirmed from this checkout; the ownership labels
above are descriptive, not invented catalog row numbers. THERMO-7 is the only
verified row identifier. Nothing here changes a Petri net or reads a task board.

The five selected drafts keep the existing spec field set and `status: proposed`.
Their future test paths and fixture names are proposals, not existing artifacts.
Given a future implementation and independently generated cases, when its named
O/S/P tests run, then both types must meet measured bounds and error contracts;
each new test must finish in under one minute. Begin each implementation with a
failing Rust test. Freeze operation order, scratch length and fixture tolerance
before implementation, and require the full gate after the scoped rows finish.

Ranked start order and decisions before work (best first):

1. C1 — [wilson_energy_coefficients](proposed/wilson_energy_coefficients.yaml): approve J/mol-to-K orientation and coefficient rounding.
2. C2 — [regular_volume](proposed/regular_volume.yaml): approve additive volumes and normalized volume amounts.
3. C3 — [margules_batch](proposed/margules_batch.yaml): approve point-major output, empty input and prevalidation policy.
4. S1 — [wilson_dn](proposed/wilson_dn.yaml): approve scratch constant and scaled-mole-amount matrix contract.
5. S2 — [nrtl_dt](proposed/nrtl_dt.yaml): approve fixed alpha/geometry and per-K derivative policy.
6. S3 — NRTL excess enthalpy: approve thermodynamic source and J/mol convention; schedule after S2.
7. S4 — UNIFAC derivatives: choose original first and authorize a separate Dortmund row.
8. S5 — Local stability: approve tangent convention and distinguish local curvature from global equilibrium.
9. A1 — Bubble temperature: approve callbacks, bracket guarantees and saturation-property ownership.
10. A3 — Parameter fitting: agree solver owner, conditioning threshold and observation rights.
11. S7 — Extended temperature form: approve new parameter type and model-by-model integration.
12. S6 — Binary LLE: approve solver domain, multiple-root behavior and the split into medium rows.
13. A2 — Gamma-phi: agree EOS integration, standard states and correction terms.
14. S8 — Lyngby: approve a permitted primary source and caller group conventions.
15. S9 — PSRK: agree EOS ownership and permitted mixing-rule research.
16. S10 — Electrolytes: select model, standard state, solvent inputs and catalog owner.
17. S11 — Parameter lookup: owner must approve redistribution terms and a specific dataset version first.
