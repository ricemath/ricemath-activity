//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_activity::electrolyte::{
    PitzerSalt, davies_ln_gamma, dhll_ln_gamma, edh_ln_gamma, pitzer_ln_gamma,
    pitzer_osmotic_coefficient,
};
use ricemath_activity::*;
use std::panic::catch_unwind;

// not here: error_kind: C-only helper of the header, no Rust function
// not here: error_kind_name: C-only helper of the header, no Rust function
// not here: version: C-only helper of the header; the Rust constant VERSION is a text
// not here: count: a getter of Interaction that takes no number and gives a whole number
// not here: force_scalar_kernel: takes a bool only and exists only with feature simd

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, Error>,
) {
    if let Err(e) = call(good) {
        panic!("{name}: the good input fails: {e}");
    }
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn table(p: f64, q: f64) -> [f64; 4] {
    [0.0, p, q, 0.0]
}

#[test]
fn binary_and_regular() {
    sweeps! {
        margules_ln_gamma(a = 0.8, b = 1.2, x = 0.3) => margules_ln_gamma(a, b, x);
        margules_gibbs_excess(a = 0.8, b = 1.2, x = 0.3) => margules_gibbs_excess(a, b, x);
        van_laar_ln_gamma(a = 0.8, b = 1.2, x = 0.3) => van_laar_ln_gamma(a, b, x);
        van_laar_gibbs_excess(a = 0.8, b = 1.2, x = 0.3) => van_laar_gibbs_excess(a, b, x);
        margules_ln_gamma_dx(a = 0.8, b = 1.2, x = 0.3) => binary::margules_ln_gamma_dx(a, b, x);
        margules_stability(a = 0.8, b = 1.2, x = 0.3) => binary::margules_stability(a, b, x);
        van_laar_ln_gamma_dx(a = 0.8, b = 1.2, x = 0.3) => binary::van_laar_ln_gamma_dx(a, b, x);
        van_laar_stability(a = 0.8, b = 1.2, x = 0.3) => binary::van_laar_stability(a, b, x);
        regular_ln_gamma(v1 = 60.0, v2 = 90.0, d1 = 15.0, d2 = 18.0, t = 300.0, x1 = 0.4, x2 = 0.6) => {
            let mut out = [0.0; 2];
            regular_ln_gamma(&[v1, v2], &[d1, d2], t, &[x1, x2], &mut out).map(|()| out)
        };
        regular_gibbs_excess(v1 = 60.0, v2 = 90.0, d1 = 15.0, d2 = 18.0, t = 300.0, x1 = 0.4, x2 = 0.6) => {
            regular_gibbs_excess(&[v1, v2], &[d1, d2], t, &[x1, x2])
        };
        regular_flory_huggins_ln_gamma(v1 = 60.0, v2 = 90.0, d1 = 15.0, d2 = 18.0, t = 300.0, x1 = 0.4, x2 = 0.6) => {
            let mut out = [0.0; 2];
            regular_flory_huggins_ln_gamma(&[v1, v2], &[d1, d2], t, &[x1, x2], &mut out).map(|()| out)
        };
        regular_flory_huggins_gibbs_excess(v1 = 60.0, v2 = 90.0, d1 = 15.0, d2 = 18.0, t = 300.0, x1 = 0.4, x2 = 0.6) => {
            regular_flory_huggins_gibbs_excess(&[v1, v2], &[d1, d2], t, &[x1, x2])
        };
        regular_ln_gamma_dn(v1 = 60.0, v2 = 90.0, d1 = 15.0, d2 = 18.0, t = 300.0, x1 = 0.4, x2 = 0.6) => {
            let mut out = [0.0; 4];
            regular::regular_ln_gamma_dn(&[v1, v2], &[d1, d2], t, &[x1, x2], &mut out).map(|()| out)
        };
        regular_flory_huggins_ln_gamma_dn(v1 = 60.0, v2 = 90.0, d1 = 15.0, d2 = 18.0, t = 300.0, x1 = 0.4, x2 = 0.6) => {
            let mut out = [0.0; 4];
            regular::regular_flory_huggins_ln_gamma_dn(&[v1, v2], &[d1, d2], t, &[x1, x2], &mut out).map(|()| out)
        };
    }
}

#[test]
fn wilson_nrtl_uniquac() {
    sweeps! {
        wilson_ln_gamma(a = -0.3, b = 0.2, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let ta = table(a, b);
            let p = Interaction::new(2, &ta, &[], &[], &[])?;
            let mut out = [0.0; 2];
            wilson_ln_gamma(&p, t, &[x1, x2], &mut [0.0; 2 * WILSON_WORK], &mut out).map(|()| out)
        };
        wilson_gibbs_excess(a = -0.3, b = 0.2, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let ta = table(a, b);
            let p = Interaction::new(2, &ta, &[], &[], &[])?;
            wilson_gibbs_excess(&p, t, &[x1, x2])
        };
        wilson_ln_gamma_dn(a = -0.3, b = 0.2, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let ta = table(a, b);
            let p = Interaction::new(2, &ta, &[], &[], &[])?;
            let mut out = [0.0; 4];
            derivatives_n::wilson_ln_gamma_dn(&p, t, &[x1, x2], &mut [0.0; 4], &mut out).map(|()| out)
        };
        wilson_ln_gamma_dt(a = -0.3, b = 0.2, c = 10.0, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let (ta, tc) = (table(a, b), table(c, -c));
            let p = Interaction::new(2, &ta, &tc, &[], &[])?;
            let mut out = [0.0; 2];
            derivatives_t::wilson_ln_gamma_dt(&p, t, &[x1, x2], &mut [0.0; 4], &mut out).map(|()| out)
        };
        wilson_excess_enthalpy(a = -0.3, b = 0.2, c = 10.0, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let (ta, tc) = (table(a, b), table(c, -c));
            let p = Interaction::new(2, &ta, &tc, &[], &[])?;
            derivatives_t::wilson_excess_enthalpy(&p, t, &[x1, x2], &mut [0.0; 4])
        };
        nrtl_ln_gamma(a = 0.3, b = -0.2, al = 0.3, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let ta = table(a, b);
            let p = Interaction::new(2, &ta, &[], &[], &[])?;
            let mut out = [0.0; 2];
            nrtl_ln_gamma(&p, &[0.0, al, al, 0.0], t, &[x1, x2], &mut [0.0; 4], &mut out).map(|()| out)
        };
        nrtl_gibbs_excess(a = 0.3, b = -0.2, al = 0.3, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let ta = table(a, b);
            let p = Interaction::new(2, &ta, &[], &[], &[])?;
            nrtl_gibbs_excess(&p, &[0.0, al, al, 0.0], t, &[x1, x2])
        };
        nrtl_ln_gamma_dn(a = 0.3, b = -0.2, al = 0.3, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let ta = table(a, b);
            let p = Interaction::new(2, &ta, &[], &[], &[])?;
            let mut out = [0.0; 4];
            nrtl::nrtl_ln_gamma_dn(&p, &[0.0, al, al, 0.0], t, &[x1, x2], &mut [0.0; 4], &mut out).map(|()| out)
        };
        nrtl_ln_gamma_dt(a = 0.3, b = -0.2, c = 10.0, al = 0.3, d = 0.001, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let (ta, tc) = (table(a, b), table(c, -c));
            let p = Interaction::new(2, &ta, &tc, &[], &[])?;
            let mut out = [0.0; 2];
            derivatives_t::nrtl_ln_gamma_dt(&p, &[0.0, al, al, 0.0], &[0.0, d, d, 0.0], t, &[x1, x2], &mut [0.0; 8], &mut out).map(|()| out)
        };
        nrtl_excess_enthalpy(a = 0.3, b = -0.2, c = 10.0, al = 0.3, d = 0.001, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let (ta, tc) = (table(a, b), table(c, -c));
            let p = Interaction::new(2, &ta, &tc, &[], &[])?;
            derivatives_t::nrtl_excess_enthalpy(&p, &[0.0, al, al, 0.0], &[0.0, d, d, 0.0], t, &[x1, x2], &mut [0.0; 8])
        };
    }
}

#[test]
fn uniquac() {
    sweeps! {
        uniquac_ln_gamma(r1 = 2.0, r2 = 3.0, q1 = 1.8, q2 = 2.5, a = 0.3, b = -0.2, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let ta = table(a, b);
            let p = Interaction::new(2, &ta, &[], &[], &[])?;
            let mut out = [0.0; 2];
            uniquac_ln_gamma(&[r1, r2], &[q1, q2], &p, t, &[x1, x2], &mut [0.0; 8], &mut out).map(|()| out)
        };
        uniquac_gibbs_excess(r1 = 2.0, r2 = 3.0, q1 = 1.8, q2 = 2.5, a = 0.3, b = -0.2, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let ta = table(a, b);
            let p = Interaction::new(2, &ta, &[], &[], &[])?;
            uniquac_gibbs_excess(&[r1, r2], &[q1, q2], &p, t, &[x1, x2])
        };
        uniquac_ln_gamma_dn(r1 = 2.0, r2 = 3.0, q1 = 1.8, q2 = 2.5, a = 0.3, b = -0.2, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let ta = table(a, b);
            let p = Interaction::new(2, &ta, &[], &[], &[])?;
            let mut out = [0.0; 4];
            uniquac::uniquac_ln_gamma_dn(&[r1, r2], &[q1, q2], &p, t, &[x1, x2], &mut [0.0; 8], &mut out).map(|()| out)
        };
        uniquac_ln_gamma_dt(r1 = 2.0, r2 = 3.0, q1 = 1.8, q2 = 2.5, a = 0.3, b = -0.2, c = 10.0, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let (ta, tc) = (table(a, b), table(c, -c));
            let p = Interaction::new(2, &ta, &tc, &[], &[])?;
            let mut out = [0.0; 2];
            derivatives_t::uniquac_ln_gamma_dt(&[r1, r2], &[q1, q2], &p, t, &[x1, x2], &mut [0.0; 8], &mut out).map(|()| out)
        };
        uniquac_excess_enthalpy(r1 = 2.0, r2 = 3.0, q1 = 1.8, q2 = 2.5, a = 0.3, b = -0.2, c = 10.0, t = 350.0, x1 = 0.4, x2 = 0.6) => {
            let (ta, tc) = (table(a, b), table(c, -c));
            let p = Interaction::new(2, &ta, &tc, &[], &[])?;
            derivatives_t::uniquac_excess_enthalpy(&[r1, r2], &[q1, q2], &p, t, &[x1, x2], &mut [0.0; 8])
        };
    }
}

macro_rules! unifac_sweeps {
    ($($name:ident => |$g:ident, $p:ident, $t:ident, $x:ident, $w:ident, $out:ident| $call:expr;)+) => {
        $(sweep(stringify!($name),
            [2.0, 3.0, 1.8, 2.5, 1.0, 0.0, 0.0, 1.0, 0.3, -0.2, 350.0, 0.4, 0.6],
            |[r1, r2, q1, q2, n11, n12, n21, n22, a, b, $t, x1, x2]| {
                let ($x, $w, mut $out) = ([x1, x2], &mut [0.0; 64][..], [0.0; 4]);
                let (rv, qv, nu) = ([r1, r2], [q1, q2], [n11, n12, n21, n22]);
                let $g = Groups::new(2, 2, &rv, &qv, &[0, 1], &nu)?;
                let ta = table(a, b);
                let $p = Interaction::new(2, &ta, &[], &[], &[])?;
                $call
            });)+
    };
}

#[test]
fn unifac_family() {
    unifac_sweeps! {
        unifac_ln_gamma => |g, p, t, x, w, out| unifac_ln_gamma(&g, &p, t, &x, w, &mut out[..2]).map(|()| out);
        unifac_gibbs_excess => |g, p, t, x, w, out| { out.reverse(); unifac_gibbs_excess(&g, &p, t, &x, w) };
        unifac_dortmund_ln_gamma => |g, p, t, x, w, out| unifac_dortmund_ln_gamma(&g, &p, t, &x, w, &mut out[..2]).map(|()| out);
        unifac_dortmund_gibbs_excess => |g, p, t, x, w, out| { out.reverse(); unifac_dortmund_gibbs_excess(&g, &p, t, &x, w) };
        unifac_ln_gamma_dt => |g, p, t, x, w, out| unifac_derivatives::unifac_ln_gamma_dt(&g, &p, t, &x, w, &mut out[..2]).map(|()| out);
        unifac_excess_enthalpy => |g, p, t, x, w, out| { out.reverse(); unifac_derivatives::unifac_excess_enthalpy(&g, &p, t, &x, w) };
        unifac_dortmund_ln_gamma_dt => |g, p, t, x, w, out| unifac_derivatives::unifac_dortmund_ln_gamma_dt(&g, &p, t, &x, w, &mut out[..2]).map(|()| out);
        unifac_dortmund_excess_enthalpy => |g, p, t, x, w, out| { out.reverse(); unifac_derivatives::unifac_dortmund_excess_enthalpy(&g, &p, t, &x, w) };
        unifac_ln_gamma_dn => |g, p, t, x, w, out| unifac_derivatives::unifac_ln_gamma_dn(&g, &p, t, &x, w, &mut out).map(|()| out);
        unifac_dortmund_ln_gamma_dn => |g, p, t, x, w, out| unifac_derivatives::unifac_dortmund_ln_gamma_dn(&g, &p, t, &x, w, &mut out).map(|()| out);
    }
}

#[test]
fn work_lengths_of_unifac() {
    for n in [0, 1, 2, usize::MAX / 4, usize::MAX / 2, usize::MAX] {
        for g in [0, 1, 2, usize::MAX / 4, usize::MAX / 2, usize::MAX] {
            run("unifac_work_len", &[], || {
                Ok::<_, Error>(unifac_work_len(n, g))
            });
            run("unifac_dt_work_len", &[], || {
                Ok::<_, Error>(unifac_derivatives::unifac_dt_work_len(g))
            });
            run("unifac_dn_work_len", &[], || {
                Ok::<_, Error>(unifac_derivatives::unifac_dn_work_len(g))
            });
        }
    }
}

fn salt(p: [f64; 5]) -> PitzerSalt<f64> {
    PitzerSalt {
        a_phi: p[0],
        beta0: p[1],
        beta1: p[2],
        c_phi: p[3],
        alpha: p[4],
        z_m: 1,
        z_x: 1,
        nu_m: 1,
        nu_x: 1,
    }
}

#[test]
fn electrolytes() {
    sweeps! {
        dhll_ln_gamma(a = 1.17, i = 0.01) => dhll_ln_gamma(a, 1, 1, i);
        edh_ln_gamma(a = 1.17, ba = 1.5, i = 0.01) => edh_ln_gamma(a, ba, 1, 1, i);
        davies_ln_gamma(a = 1.17, i = 0.01) => davies_ln_gamma(a, 1, 1, i);
        pitzer_ln_gamma(a = 0.39, b0 = 0.0765, b1 = 0.2664, c = 0.00127, al = 2.0, m = 0.1) => {
            pitzer_ln_gamma(&salt([a, b0, b1, c, al]), m)
        };
        pitzer_osmotic_coefficient(a = 0.39, b0 = 0.0765, b1 = 0.2664, c = 0.00127, al = 2.0, m = 0.1) => {
            pitzer_osmotic_coefficient(&salt([a, b0, b1, c, al]), m)
        };
    }
    // The whole numbers: 0, -1 as the largest value, and the extremes of the type.
    for z in [0, 1, 2, u32::MAX] {
        for z2 in [0, 1, u32::MAX] {
            run("dhll_ln_gamma", &[], || dhll_ln_gamma(1.17, z, z2, 0.01));
            run("edh_ln_gamma", &[], || edh_ln_gamma(1.17, 1.5, z, z2, 0.01));
            run("davies_ln_gamma", &[], || {
                davies_ln_gamma(1.17, z, z2, 0.01)
            });
            let mut s = salt([0.39, 0.0765, 0.2664, 0.00127, 2.0]);
            (s.z_m, s.z_x, s.nu_m, s.nu_x) = (z, z2, z2, z);
            run("pitzer_ln_gamma", &[], || pitzer_ln_gamma(&s, 0.1));
            run("pitzer_osmotic_coefficient", &[], || {
                pitzer_osmotic_coefficient(&s, 0.1)
            });
        }
    }
}

#[test]
fn vle() {
    sweeps! {
        bubble_pressure(p1 = 1.0e5, p2 = 3.0e4, x1 = 0.4, x2 = 0.6) => {
            let mut y = [0.0; 2];
            bubble_pressure(&[p1, p2], &[x1, x2], |_, lg| { lg.fill(0.0); Ok(()) }, &mut y).map(|p| (p, y))
        };
        dew_pressure(p1 = 1.0e5, p2 = 3.0e4, y1 = 0.4, y2 = 0.6) => {
            let (mut work, mut x) = ([0.0; 2], [0.0; 2]);
            dew_pressure(&[p1, p2], &[y1, y2], |_, lg| { lg.fill(0.0); Ok(()) }, &mut work, &mut x).map(|p| (p, x))
        };
    }
}

/// A lane that gives a value has no NaN and its inputs have none.
fn lane<R: Debug>(name: &str, a: &[f64], out: Result<(), BatchError>, lanes: &[Result<R, Error>]) {
    assert!(out.is_ok(), "{name}{a:?}: lengths are equal");
    run(name, a, || {
        lanes[0].as_ref().map(|v| format!("{v:?}")).map_err(|e| *e)
    });
}

#[test]
fn batch_lanes() {
    for x in SPECIAL {
        for y in SPECIAL {
            for z in [0.3, f64::NAN, f64::INFINITY, -0.0, 1.0] {
                let a = [x, y, z];
                let name = "margules_ln_gamma_batch";
                let mut out = [Ok([0.0; 2]); 1];
                let r = margules_ln_gamma_batch(&[x], &[y], &[z], &mut out);
                lane(name, &a, r, &out);
                let name = "margules_gibbs_excess_batch";
                let mut out = [Ok(0.0); 1];
                let r = margules_gibbs_excess_batch(&[x], &[y], &[z], &mut out);
                lane(name, &a, r, &out);
                let name = "van_laar_ln_gamma_batch";
                let mut out = [Ok([0.0; 2]); 1];
                let r = van_laar_ln_gamma_batch(&[x], &[y], &[z], &mut out);
                lane(name, &a, r, &out);
                let name = "van_laar_gibbs_excess_batch";
                let mut out = [Ok(0.0); 1];
                let r = van_laar_gibbs_excess_batch(&[x], &[y], &[z], &mut out);
                lane(name, &a, r, &out);
            }
        }
    }
    assert_ne!(batch_kernel(), "");
    // Wrong lane counts and empty lists are an error, never a panic.
    for n in [0, 1, 2] {
        let mut out = [Ok(0.0); 1];
        run("margules_gibbs_excess_batch", &[], || {
            margules_gibbs_excess_batch(&vec![0.1; n], &[0.1], &[0.3], &mut out)
        });
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let tab = table(0.3, -0.2);
    let p = Interaction::new(2, &tab, &[], &[], &[]).unwrap();
    for len in [0, 1, 3, 5] {
        let x = vec![0.5; len];
        let v = vec![1.0; len];
        for out_len in [0, 1, 3] {
            let mut out = vec![0.0; out_len];
            let mut work = vec![0.0; out_len];
            run("wilson_ln_gamma", &[], || {
                wilson_ln_gamma(&p, 300.0, &x, &mut work, &mut out)
            });
            run("nrtl_ln_gamma", &[], || {
                nrtl_ln_gamma(&p, &v, 300.0, &x, &mut work, &mut out)
            });
            run("uniquac_ln_gamma", &[], || {
                uniquac_ln_gamma(&v, &v, &p, 300.0, &x, &mut work, &mut out)
            });
            run("regular_ln_gamma", &[], || {
                regular_ln_gamma(&v, &v, 300.0, &x, &mut out)
            });
            run("bubble_pressure", &[], || {
                bubble_pressure(
                    &v,
                    &x,
                    |_, lg| {
                        lg.fill(0.0);
                        Ok(())
                    },
                    &mut out,
                )
            });
            run("dew_pressure", &[], || {
                dew_pressure(
                    &v,
                    &x,
                    |_, lg| {
                        lg.fill(0.0);
                        Ok(())
                    },
                    &mut work,
                    &mut out,
                )
            });
            run("unifac_ln_gamma", &[], || {
                let g = Groups::new(2, 2, &v, &v, &[0, 1], &x)?;
                unifac_ln_gamma(&g, &p, 300.0, &x, &mut work, &mut out)
            });
        }
        run("wilson_gibbs_excess", &[], || {
            wilson_gibbs_excess(&p, 300.0, &x)
        });
        run("nrtl_gibbs_excess", &[], || {
            nrtl_gibbs_excess(&p, &v, 300.0, &x)
        });
        run("uniquac_gibbs_excess", &[], || {
            uniquac_gibbs_excess(&v, &v, &p, 300.0, &x)
        });
        run("regular_gibbs_excess", &[], || {
            regular_gibbs_excess(&v, &v, 300.0, &x)
        });
    }
    for n in [0, usize::MAX] {
        run("Interaction::new", &[], || {
            Interaction::<f64>::new(n, &[], &[], &[], &[])
        });
    }
}
