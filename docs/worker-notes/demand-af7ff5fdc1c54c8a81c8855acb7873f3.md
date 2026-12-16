# Worker notes, post-check fix run

- Plan: fix pyright/vulture errors in gen_electrolyte.py; cut the change from 629 net lines to at most 400, same API and tests.
- Rewrote src/electrolyte.rs (one private pitzer fn), tests and generator. Next: regenerate table, cargo test, gate.
