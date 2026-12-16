# Worker notes, post-check fix run

- Plan: fix pyright/vulture errors in gen_electrolyte.py; cut the change from 629 net lines to at most 400.
- Done: about 400 lines; cargo test, clippy, fmt, fn docs pass; PITZER_B is now private. gate.sh needed approval, not run.
