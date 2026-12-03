//! Numbered WebAssembly calls; see docs/wasm.md for the wire format.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_calls_clear_results() {
        for (f, a) in [(0, vec![]), (29, vec![1.0; 3]), (0, vec![1.0; 4])] {
            STATE.with(|s| s.borrow_mut().args = a);
            assert_eq!(run::<f64>(f), RM_ACTIVITY_WASM_BAD_CALL);
            STATE.with(|s| assert!(s.borrow().out.is_empty()));
        }
    }
    #[test]
    fn names_follow_c_exports() {
        let source = include_str!("../../capi/src/lib.rs");
        let names: Vec<_> = source.lines().filter(|s| s.starts_with("export!(\"")).map(|s| s.split(", ").nth(1).unwrap().trim_start_matches("rm_activity_")).chain(core::iter::once("unifac_work_len")).collect();
        assert_eq!(FUNCTION_NAMES.len(), 29);
        for (actual, expected) in FUNCTION_NAMES.iter().zip(&names) { assert_eq!(actual.to_str().unwrap(), *expected); }
    }
}
