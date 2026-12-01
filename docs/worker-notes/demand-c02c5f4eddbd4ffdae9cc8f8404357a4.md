# ACTIVITY-NRTL

Implement `nrtl_ln_gamma` and `nrtl_gibbs_excess` in `src/nrtl.rs` from the module doc, with `tests/nrtl.rs` modeled on Wilson and `spec/nrtl.yaml` set to `implemented`.

Operation order is the module doc (compute in f64, recompute tau and G, store S_j and C_j in work). No other files except this note.

Next: count fixture rows, write the failing tests, then the functions.
