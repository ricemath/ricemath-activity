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
    fn bits<T: Float>() {
        let cv = |v: &[f64]| v.iter().copied().map(T::from_f64).collect::<Vec<_>>();
        let (a, b, z, t) = (T::from_f64(0.7), T::from_f64(1.3), T::from_f64(0.3), T::from_f64(310.1));
        let (tab, r, q, x, alpha, nu) = (cv(&[0.0, 0.7, -0.2, 0.0]), cv(&[1.1, 1.7]), cv(&[0.9, 1.3]), cv(&[0.3, 0.7]), cv(&[0.0, 0.3, 0.3, 0.0]), cv(&[1.0, 2.0, 2.0, 1.0]));
        let (v, delta, psat) = (cv(&[0.0001, 0.0002]), cv(&[18000.0, 21000.0]), cv(&[10.1, 20.3]));
        let interaction = Interaction::new(2, &tab, &[], &[], &[]).unwrap();
        let groups = Groups::new(2, 2, &r, &q, &[0, 1], &nu).unwrap();
        let mut work = vec![0.0; 32];
        let table_wire = [2.0, 4.0, 0.0, 0.7, -0.2, 0.0, 0.0, 0.0, 0.0];
        let groups_wire = [2.0, 2.0, 2.0, 1.1, 1.7, 2.0, 0.9, 1.3, 2.0, 0.0, 1.0, 4.0, 1.0, 2.0, 2.0, 1.0];
        let mut actual = vec![];
        call::<T>(0, &vec![0.7, 1.3, 0.3], &mut actual).unwrap();
        let expected = binary::margules_ln_gamma(a,b,z).unwrap().to_vec();
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "margules_ln_gamma");
        call::<T>(1, &vec![0.7, 1.3, 0.3], &mut actual).unwrap();
        let expected = vec![binary::margules_gibbs_excess(a,b,z).unwrap()];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "margules_gibbs_excess");
        call::<T>(2, &vec![0.7, 1.3, 0.3], &mut actual).unwrap();
        let expected = binary::van_laar_ln_gamma(a,b,z).unwrap().to_vec();
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "van_laar_ln_gamma");
        call::<T>(3, &vec![0.7, 1.3, 0.3], &mut actual).unwrap();
        let expected = vec![binary::van_laar_gibbs_excess(a,b,z).unwrap()];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "van_laar_gibbs_excess");
        call::<T>(4, &[table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);2]; wilson::wilson_ln_gamma(&interaction,t,&x,&mut work,&mut expected).unwrap(); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "wilson_ln_gamma");
        call::<T>(5, &[table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = vec![wilson::wilson_gibbs_excess(&interaction,t,&x).unwrap()];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "wilson_gibbs_excess");
        call::<T>(6, &[table_wire.as_slice(), &[4.0, 0.0, 0.3, 0.3, 0.0, 310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);2]; nrtl::nrtl_ln_gamma(&interaction,&alpha,t,&x,&mut work,&mut expected).unwrap(); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "nrtl_ln_gamma");
        call::<T>(7, &[table_wire.as_slice(), &[4.0, 0.0, 0.3, 0.3, 0.0, 310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = vec![nrtl::nrtl_gibbs_excess(&interaction,&alpha,t,&x).unwrap()];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "nrtl_gibbs_excess");
        call::<T>(8, &[&[2.0, 1.1, 1.7, 2.0, 0.9, 1.3][..], table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);2]; uniquac::uniquac_ln_gamma(&r,&q,&interaction,t,&x,&mut work,&mut expected).unwrap(); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "uniquac_ln_gamma");
        call::<T>(9, &[&[2.0, 1.1, 1.7, 2.0, 0.9, 1.3][..], table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = vec![uniquac::uniquac_gibbs_excess(&r,&q,&interaction,t,&x).unwrap()];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "uniquac_gibbs_excess");
        call::<T>(10, &vec![2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);2]; regular::regular_ln_gamma(&v,&delta,t,&x,&mut expected).unwrap(); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "regular_ln_gamma");
        call::<T>(11, &vec![2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &mut actual).unwrap();
        let expected = vec![regular::regular_gibbs_excess(&v,&delta,t,&x).unwrap()];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "regular_gibbs_excess");
        call::<T>(12, &vec![2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);2]; regular::regular_flory_huggins_ln_gamma(&v,&delta,t,&x,&mut expected).unwrap(); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "regular_flory_huggins_ln_gamma");
        call::<T>(13, &vec![2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &mut actual).unwrap();
        let expected = vec![regular::regular_flory_huggins_gibbs_excess(&v,&delta,t,&x).unwrap()];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "regular_flory_huggins_gibbs_excess");
        call::<T>(14, &[groups_wire.as_slice(), table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);2]; unifac::unifac_ln_gamma(&groups,&interaction,t,&x,&mut work,&mut expected).unwrap(); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "unifac_ln_gamma");
        call::<T>(15, &[groups_wire.as_slice(), table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = vec![unifac::unifac_gibbs_excess(&groups,&interaction,t,&x,&mut work).unwrap()];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "unifac_gibbs_excess");
        call::<T>(16, &[groups_wire.as_slice(), table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);2]; unifac_dortmund::unifac_dortmund_ln_gamma(&groups,&interaction,t,&x,&mut work,&mut expected).unwrap(); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "unifac_dortmund_ln_gamma");
        call::<T>(17, &[groups_wire.as_slice(), table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = vec![unifac_dortmund::unifac_dortmund_gibbs_excess(&groups,&interaction,t,&x,&mut work).unwrap()];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "unifac_dortmund_gibbs_excess");
        call::<T>(18, &vec![2.0, 2.0], &mut actual).unwrap();
        let expected = vec![T::from_f64(8.0)];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "unifac_work_len");
        call::<T>(19, &vec![0.7, 1.3, 0.3], &mut actual).unwrap();
        let expected = binary::margules_ln_gamma_dx(a,b,z).unwrap().to_vec();
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "margules_ln_gamma_dx");
        call::<T>(20, &vec![0.7, 1.3, 0.3], &mut actual).unwrap();
        let expected = vec![binary::margules_stability(a,b,z).unwrap()];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "margules_stability");
        call::<T>(21, &vec![0.7, 1.3, 0.3], &mut actual).unwrap();
        let expected = binary::van_laar_ln_gamma_dx(a,b,z).unwrap().to_vec();
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "van_laar_ln_gamma_dx");
        call::<T>(22, &vec![0.7, 1.3, 0.3], &mut actual).unwrap();
        let expected = vec![binary::van_laar_stability(a,b,z).unwrap()];
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "van_laar_stability");
        call::<T>(23, &[table_wire.as_slice(), &[4.0, 0.0, 0.3, 0.3, 0.0, 310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);4]; nrtl::nrtl_ln_gamma_dn(&interaction,&alpha,t,&x,&mut work,&mut expected).unwrap(); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "nrtl_ln_gamma_dn");
        call::<T>(24, &vec![2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);4]; regular::regular_ln_gamma_dn(&v,&delta,t,&x,&mut expected).unwrap(); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "regular_ln_gamma_dn");
        call::<T>(25, &vec![2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);4]; regular::regular_flory_huggins_ln_gamma_dn(&v,&delta,t,&x,&mut expected).unwrap(); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "regular_flory_huggins_ln_gamma_dn");
        call::<T>(26, &[&[2.0, 1.1, 1.7, 2.0, 0.9, 1.3][..], table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);4]; uniquac::uniquac_ln_gamma_dn(&r,&q,&interaction,t,&x,&mut work,&mut expected).unwrap(); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "uniquac_ln_gamma_dn");
        call::<T>(27, &vec![2.0, 10.1, 20.3, 7.0, 0.3, 0.7], &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);2]; let pressure = vle::bubble_pressure(&psat,&x,|_, lg| { lg.fill(T::from_f64(0.0)); Ok(()) },&mut expected).unwrap(); expected.insert(0,pressure); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "bubble_pressure");
        call::<T>(28, &vec![2.0, 10.1, 20.3, 7.0, 0.3, 0.7], &mut actual).unwrap();
        let expected = { let mut expected = vec![T::from_f64(0.0);2]; let pressure = vle::dew_pressure(&psat,&x,|_, lg| { lg.fill(T::from_f64(0.0)); Ok(()) },&mut vec![T::from_f64(0.0);2],&mut expected).unwrap(); expected.insert(0,pressure); expected };
        assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>(), "dew_pressure");
    }
    #[test]
    fn all_core_bits() { bits::<f64>(); bits::<f32>(); }
}
