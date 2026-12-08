# Worker notes: ACTIVITY-README-FOR-RUST-USERS

Plan: rewrite README.md for crates.io users (intro, Install, Example, guides, tables, Other languages, Citations).
Remove factory-progress block and publish-state text. Add tests/readme_for_users.rs that checks the structure.
Keep the README example in sync with tests/doc_examples.rs. Run tools/gate.sh at the end.

- Read README.md, AGENTS.md, docs status sections, tests/doc_examples.rs.
- README had no factory-progress block; stale C text (no bubble/dew) replaced, c-api.md now documents them.
- Excel Office.js and XLL marked partial (their docs say bubble/dew have no worksheet form); others complete.
- Updated heading list in readme_sections_and_example_match (doc_examples.rs). Added tests/readme_for_users.rs. Tests pass.
- Mistake: one Write put a placeholder README.md one folder above the work tree; not deleted (no rm allowed).
- Next: run tools/gate.sh.
- tools/gate.sh needed a permission this session does not have; not run. cargo fmt --check, clippy -D warnings
  and the full cargo test pass. Last line: the work is done; the launcher gate must confirm GATE GREEN.
