//! Stateless C bindings for activity models.
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(test)]
mod tests {
    use super::*;
    use core::{mem::{offset_of, size_of}, ptr};

    macro_rules! parity {
        ($test:ident, $t:ty, $ml:ident, $mg:ident, $vl:ident, $vg:ident, $wl:ident, $wg:ident) => {
            #[test]
            fn $test() {
                let (a12, a21, x1) = (1.2 as $t, 0.7 as $t, 0.3 as $t);
                let mut pair = [0.0 as $t; 2];
                for (abi, core) in [($ml as unsafe extern "C" fn(_, _, _, _) -> _, ricemath_activity::binary::margules_ln_gamma::<$t> as fn(_, _, _) -> _), ($vl, ricemath_activity::binary::van_laar_ln_gamma::<$t>)] {
                    // SAFETY: pair is writable for two values.
                    assert_eq!(unsafe { abi(a12, a21, x1, pair.as_mut_ptr()) }, 0);
                    assert_eq!(pair.map(<$t>::to_bits), core(a12, a21, x1).unwrap().map(<$t>::to_bits));
                }
                let mut out = 0.0 as $t;
                for (abi, core) in [($mg as unsafe extern "C" fn(_, _, _, _) -> _, ricemath_activity::binary::margules_gibbs_excess::<$t> as fn(_, _, _) -> _), ($vg, ricemath_activity::binary::van_laar_gibbs_excess::<$t>)] {
                    // SAFETY: out is writable for one value.
                    assert_eq!(unsafe { abi(a12, a21, x1, &mut out) }, 0);
                    assert_eq!(out.to_bits(), core(a12, a21, x1).unwrap().to_bits());
                }
                let a = [0.0 as $t, -0.3 as $t, 0.2 as $t, 0.0 as $t];
                let x = [0.3 as $t, 0.7 as $t];
                let table = RmActivityInteraction { n: 2, a: a.as_ptr(), a_len: 4, b: ptr::null(), b_len: 0, e: ptr::null(), e_len: 0, f: ptr::null(), f_len: 0 };
                let core = Interaction::new(2, &a, &[], &[], &[]).unwrap();
                let (mut work, mut expected) = ([0.0; 2], [0.0 as $t; 2]);
                ricemath_activity::wilson::wilson_ln_gamma(&core, 350.0 as $t, &x, &mut work, &mut expected).unwrap();
                // SAFETY: arrays are live, correctly sized, and disjoint.
                assert_eq!(unsafe { $wl(&table, 350.0 as $t, x.as_ptr(), 2, work.as_mut_ptr(), 2, pair.as_mut_ptr(), 2) }, 0);
                assert_eq!(pair.map(<$t>::to_bits), expected.map(<$t>::to_bits));
                // SAFETY: table and x are readable; out is disjoint and writable.
                assert_eq!(unsafe { $wg(&table, 350.0 as $t, x.as_ptr(), 2, &mut out) }, 0);
                assert_eq!(out.to_bits(), ricemath_activity::wilson::wilson_gibbs_excess(&core, 350.0 as $t, &x).unwrap().to_bits());
            }
        };
    }
    parity!(bits_f64, f64, rm_activity_margules_ln_gamma, rm_activity_margules_gibbs_excess, rm_activity_van_laar_ln_gamma, rm_activity_van_laar_gibbs_excess, rm_activity_wilson_ln_gamma, rm_activity_wilson_gibbs_excess);
    parity!(bits_f32, f32, rm_activity_margules_ln_gamma_f32, rm_activity_margules_gibbs_excess_f32, rm_activity_van_laar_ln_gamma_f32, rm_activity_van_laar_gibbs_excess_f32, rm_activity_wilson_ln_gamma_f32, rm_activity_wilson_gibbs_excess_f32);

    #[test]
    fn errors_and_null_precedence() {
        let (mut pair, mut work) = ([42.0; 2], [0.0; 2]);
        let x = [0.3, 0.7];
        let a = [0.0; 4];
        let mut table = RmActivityInteraction { n: 2, a: a.as_ptr(), a_len: 3, b: ptr::null(), b_len: 0, e: ptr::null(), e_len: 0, f: ptr::null(), f_len: 0 };
        // SAFETY: pair holds two writable values; NaN is checked by the core.
        assert_eq!(unsafe { rm_activity_margules_ln_gamma(f64::NAN, 1.0, 0.3, pair.as_mut_ptr()) }, 257);
        assert_eq!(pair.map(f64::to_bits), [42.0_f64.to_bits(); 2]);
        // SAFETY: all nonnull pointers refer to live disjoint arrays of the stated lengths.
        assert_eq!(unsafe { rm_activity_wilson_ln_gamma(&table, 350.0, x.as_ptr(), 2, work.as_mut_ptr(), 2, pair.as_mut_ptr(), 2) }, 257);
        table.a_len = 4;
        // SAFETY: work holds at least the one stated element.
        assert_eq!(unsafe { rm_activity_wilson_ln_gamma(&table, 350.0, x.as_ptr(), 2, work.as_mut_ptr(), 1, pair.as_mut_ptr(), 2) }, 1281);
        table.b_len = 4;
        // SAFETY: the null table field is rejected before slice creation.
        assert_eq!(unsafe { rm_activity_wilson_ln_gamma(&table, 350.0, x.as_ptr(), 2, work.as_mut_ptr(), 2, pair.as_mut_ptr(), 2) }, 260);
        table.b_len = 0;
        // SAFETY: null x is rejected even with zero length.
        assert_eq!(unsafe { rm_activity_wilson_ln_gamma(&table, 350.0, ptr::null(), 0, work.as_mut_ptr(), 2, pair.as_mut_ptr(), 2) }, 772);
        assert_eq!(error_code(&Error::NoValue { reason: "test" }, &[]), 2);
        assert_eq!(error_code(&Error::NotConverged { steps: 7 }, &[]), 3);
        assert_eq!(error_code(&Error::InvalidInput { name: "missing", reason: "test" }, &[&["x"]]), 1);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn layout() {
        macro_rules! check {
            ($t:ty) => {
                assert_eq!(size_of::<RmActivityInteraction<$t>>(), 72);
                assert_eq!([offset_of!(RmActivityInteraction<$t>, n), offset_of!(RmActivityInteraction<$t>, a), offset_of!(RmActivityInteraction<$t>, a_len), offset_of!(RmActivityInteraction<$t>, b), offset_of!(RmActivityInteraction<$t>, b_len), offset_of!(RmActivityInteraction<$t>, e), offset_of!(RmActivityInteraction<$t>, e_len), offset_of!(RmActivityInteraction<$t>, f), offset_of!(RmActivityInteraction<$t>, f_len)], [0, 8, 16, 24, 32, 40, 48, 56, 64]);
            };
        }
        check!(f64);
        check!(f32);
    }
}
