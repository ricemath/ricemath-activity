# Release 0.1.0: owner checklist

The release preparation publishes nothing. Version 0.1.0 keeps `publish = false`.
The owner performs the following steps after reviewing the release and package contents.

1. Decide whether the package should include `tests/fixtures/`, `tools/`, and worker notes.
   The task estimated the fixtures at about 0.2 MB; this checkout measures 506,675 bytes
   (about 0.51 MB) across `tests/fixtures/`. They contain invented test inputs and generated values,
   not published model parameter tables. Review the list below before changing package selection.
2. Remove `publish = false` from `Cargo.toml` when ready for the first publish.
3. Run `nice -n 10 tools/gate.sh`; require exit 0 and the final line `GATE GREEN`.
4. Run `cargo package --offline --locked --list` from a clean checkout and review the final file list.
5. Run `cargo publish --dry-run` and review the result before publishing.
6. Run `cargo publish` for the first publish of version 0.1.0.
7. Tag the published release `v0.1.0`.

## Open points carried from PLAN.md

- Scope cut 1: the owner decides on parameter tables only after their licence terms are checked
  and recorded in `PROVENANCE.md`. No published UNIFAC, Dortmund, NRTL or UNIQUAC table is included.
- Scope addition 2: Margules, van Laar, bubble and dew pressure are implemented in 0.1;
  the owner retains the decision on their inclusion.
- Scope cut 3: excess enthalpy, temperature and composition derivatives, stability tests,
  liquid-liquid flash, electrolyte models, Lyngby UNIFAC, PSRK and non-ideal-vapor gamma-phi
  remain outside 0.1.
- Scope cut 4: interaction temperature forms with t^2 or 1/t^2 terms remain later work.
- No paper or book has been read for the citations: `read: none`, locator `missing` remain.
- The seed's unmet stub tolerances are resolved by the implemented functions and committed
  validation report. An independent route X remains absent; the owner may install a candidate
  for a later validation row. Fixture agreement is not a bound for every valid input.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv` lint; a build with the actual
  1.85 toolchain remains unverified.
- No CI workflow is provided. The owner decides on CI. Speed remains unmeasured.
- C, WebAssembly, Go and Python bindings, calculator pages and units remain later work.

## Validation observed during preparation

`tools/gate.sh` exits 0 and ends with `GATE GREEN`. The standard and no_std Rust tests,
report comparison, clippy, rustdoc and microcontroller build pass. However, the lint checker
reports `examples/validation_report.rs: exception count 3 differs from baseline 1`.
The gate continues because this check is the first command of an `&&` list. The example,
lint baseline and gate are unchanged from the base; resolving this existing diagnostic
is an owner follow-up before publishing. A green final line alone does not clear it.

## Package contents observed during preparation

Command: `cargo package --offline --locked --list --allow-dirty`.
This is a file listing, not a publish or an archive verification build. Cargo supplies
`.cargo_vcs_info.json` and `Cargo.toml.orig` as package metadata.
Both `tests/fixtures/` and `tools/` are included, as the output below shows.
The owner decides whether to retain the fixtures and other development files.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-2e95aff738ac479b8503bb27b0e116d5.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/binary.yaml`
- `spec/nrtl.yaml`
- `spec/regular.yaml`
- `spec/unifac.yaml`
- `spec/unifac_dortmund.yaml`
- `spec/uniquac.yaml`
- `spec/vle.yaml`
- `spec/wilson.yaml`
- `src/binary.rs`
- `src/error.rs`
- `src/float.rs`
- `src/groups.rs`
- `src/interaction.rs`
- `src/lib.rs`
- `src/nrtl.rs`
- `src/regular.rs`
- `src/unifac.rs`
- `src/unifac_dortmund.rs`
- `src/uniquac.rs`
- `src/vle.rs`
- `src/wilson.rs`
- `tests/binary.rs`
- `tests/common/mod.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/nrtl.rs`
- `tests/regular.rs`
- `tests/replay_guard.rs`
- `tests/unifac.rs`
- `tests/unifac_dortmund.rs`
- `tests/uniquac.rs`
- `tests/vle.rs`
- `tests/wilson.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
