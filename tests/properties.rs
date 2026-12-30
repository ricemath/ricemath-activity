//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_activity::electrolyte::{
    PitzerSalt, davies_ln_gamma, dhll_ln_gamma, pitzer_osmotic_coefficient,
};
use ricemath_activity::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// The error is relative to `want`, with an absolute floor of `tolerance` near zero.
fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0),
        "{what}: {got:e}, not {want:e}"
    );
}

fn sum_x_ln_gamma(x: &[f64], ln_gamma: &[f64]) -> f64 {
    x.iter().zip(ln_gamma).map(|(a, b)| a * b).sum()
}

#[test]
fn binary_models_have_the_identity_and_the_symmetry() {
    law(13, [(-3.0, 3.0), (-3.0, 3.0), (0.01, 0.99)], |[a, b, x]| {
        let g = margules_ln_gamma(a, b, x).unwrap();
        let ge = margules_gibbs_excess(a, b, x).unwrap();
        close("margules gE", sum_x_ln_gamma(&[x, 1.0 - x], &g), ge, 1e-12);
        // Exchange of the components: swap the parameters and the composition.
        let h = margules_ln_gamma(b, a, 1.0 - x).unwrap();
        close("margules swap 1", h[1], g[0], 1e-12);
        close("margules swap 2", h[0], g[1], 1e-12);
        let (a, b) = (a.abs() + 0.1, b.abs() + 0.1);
        let g = van_laar_ln_gamma(a, b, x).unwrap();
        let ge = van_laar_gibbs_excess(a, b, x).unwrap();
        close("van Laar gE", sum_x_ln_gamma(&[x, 1.0 - x], &g), ge, 1e-11);
        let h = van_laar_ln_gamma(b, a, 1.0 - x).unwrap();
        close("van Laar swap 1", h[1], g[0], 1e-11);
        close("van Laar swap 2", h[0], g[1], 1e-11);
    });
}

#[test]
fn wilson_and_nrtl_have_the_identity_and_vanish_with_zero_parameters() {
    law(
        21,
        [(-0.5, 0.5), (-0.5, 0.5), (200.0, 500.0), (0.05, 0.95)],
        |[a, b, t, x]| {
            let tab = [0.0, a, b, 0.0];
            let p = Interaction::new(2, &tab, &[], &[], &[]).unwrap();
            let xs = [x, 1.0 - x];
            let mut g = [0.0; 2];
            let mut work = [0.0; 4];
            wilson_ln_gamma(&p, t, &xs, &mut work, &mut g).unwrap();
            let ge = wilson_gibbs_excess(&p, t, &xs).unwrap();
            close("wilson gE", sum_x_ln_gamma(&xs, &g), ge, 1e-12);
            let alpha = [0.0, 0.3, 0.3, 0.0];
            nrtl_ln_gamma(&p, &alpha, t, &xs, &mut work, &mut g).unwrap();
            let ge = nrtl_gibbs_excess(&p, &alpha, t, &xs).unwrap();
            close("nrtl gE", sum_x_ln_gamma(&xs, &g), ge, 1e-12);
            let zero = Interaction::new(2, &[], &[], &[], &[]).unwrap();
            nrtl_ln_gamma(&zero, &alpha, t, &xs, &mut work, &mut g).unwrap();
            assert!(g.iter().all(|v| v.abs() < 1e-14), "nrtl with tau 0: {g:?}");
        },
    );
}

#[test]
fn uniquac_has_the_identity() {
    law(
        5,
        [
            (0.5, 5.0),
            (0.5, 5.0),
            (0.5, 5.0),
            (0.5, 5.0),
            (-0.5, 0.5),
            (-0.5, 0.5),
            (250.0, 450.0),
            (0.05, 0.95),
        ],
        |[r1, r2, q1, q2, a, b, t, x]| {
            let tab = [0.0, a, b, 0.0];
            let p = Interaction::new(2, &tab, &[], &[], &[]).unwrap();
            let xs = [x, 1.0 - x];
            let (mut g, mut work) = ([0.0; 2], [0.0; 8]);
            uniquac_ln_gamma(&[r1, r2], &[q1, q2], &p, t, &xs, &mut work, &mut g).unwrap();
            let ge = uniquac_gibbs_excess(&[r1, r2], &[q1, q2], &p, t, &xs).unwrap();
            close("uniquac gE", sum_x_ln_gamma(&xs, &g), ge, 1e-11);
        },
    );
}

#[test]
fn unifac_models_have_the_identity() {
    law(
        8,
        [
            (0.5, 4.0),
            (0.5, 4.0),
            (-0.5, 0.5),
            (-0.5, 0.5),
            (250.0, 450.0),
            (0.05, 0.95),
        ],
        |[r1, r2, a, b, t, x]| {
            let (rv, qv) = ([r1, r2], [r1 * 0.9, r2 * 0.8]);
            let groups = Groups::new(2, 2, &rv, &qv, &[0, 1], &[1.0, 0.0, 0.0, 2.0]).unwrap();
            let tab = [0.0, a, b, 0.0];
            let p = Interaction::new(2, &tab, &[], &[], &[]).unwrap();
            let xs = [x, 1.0 - x];
            let (mut g, mut work) = ([0.0; 2], [0.0; 64]);
            unifac_ln_gamma(&groups, &p, t, &xs, &mut work, &mut g).unwrap();
            let ge = unifac_gibbs_excess(&groups, &p, t, &xs, &mut work).unwrap();
            close("unifac gE", sum_x_ln_gamma(&xs, &g), ge, 1e-11);
            unifac_dortmund_ln_gamma(&groups, &p, t, &xs, &mut work, &mut g).unwrap();
            let ge = unifac_dortmund_gibbs_excess(&groups, &p, t, &xs, &mut work).unwrap();
            close("dortmund gE", sum_x_ln_gamma(&xs, &g), ge, 1e-11);
        },
    );
}

#[test]
fn regular_solution_has_the_identity_and_is_zero_for_equal_parameters() {
    law(
        34,
        [
            (40.0, 150.0),
            (40.0, 150.0),
            (12.0, 25.0),
            (12.0, 25.0),
            (250.0, 450.0),
            (0.05, 0.95),
        ],
        |[v1, v2, d1, d2, t, x]| {
            let (v, d, xs) = ([v1, v2], [d1, d2], [x, 1.0 - x]);
            let mut g = [0.0; 2];
            regular_ln_gamma(&v, &d, t, &xs, &mut g).unwrap();
            let ge = regular_gibbs_excess(&v, &d, t, &xs).unwrap();
            close("regular gE", sum_x_ln_gamma(&xs, &g), ge, 1e-11);
            regular_flory_huggins_ln_gamma(&v, &d, t, &xs, &mut g).unwrap();
            let ge = regular_flory_huggins_gibbs_excess(&v, &d, t, &xs).unwrap();
            close("flory gE", sum_x_ln_gamma(&xs, &g), ge, 1e-11);
            let same = [d1, d1];
            regular_ln_gamma(&[v1, v1], &same, t, &xs, &mut g).unwrap();
            assert!(g.iter().all(|u| u.abs() < 1e-12), "equal parameters: {g:?}");
        },
    );
}

#[test]
fn bubble_and_dew_pressure_are_a_round_trip() {
    law(
        55,
        [(1.0e4, 1.0e6), (1.0e4, 1.0e6), (0.05, 0.95), (-0.5, 0.5)],
        |[p1, p2, x, a]| {
            let (psat, xs) = ([p1, p2], [x, 1.0 - x]);
            let tab = [0.0, a, a, 0.0];
            let p = Interaction::new(2, &tab, &[], &[], &[]).unwrap();
            let model = |c: &[f64], out: &mut [f64]| {
                let mut work = [0.0; 4];
                wilson_ln_gamma(&p, 350.0, c, &mut work, out)
            };
            let mut y = [0.0; 2];
            let pb = bubble_pressure(&psat, &xs, model, &mut y).unwrap();
            close("ideal bound", y[0] + y[1], 1.0, 1e-12);
            let (mut work, mut back) = ([0.0; 2], [0.0; 2]);
            let pd = dew_pressure(&psat, &y, model, &mut work, &mut back).unwrap();
            close("dew pressure", pd, pb, 1e-9);
            close("dew liquid", back[0], x, 1e-9);
        },
    );
}

#[test]
fn electrolyte_laws_hold() {
    law(89, [(0.3, 2.0), (0.001, 0.5)], |[a, i]| {
        let low = dhll_ln_gamma(a, 1, 1, i).unwrap();
        let high = dhll_ln_gamma(a, 1, 1, i * 1.5).unwrap();
        assert!(
            low < 0.0 && high < low,
            "limiting law is negative and falls: {low} {high}"
        );
        close(
            "charge scale",
            dhll_ln_gamma(a, 2, 2, i).unwrap(),
            4.0 * low,
            1e-12,
        );
        close(
            "davies at zero",
            davies_ln_gamma(a, 1, 1, 0.0).unwrap(),
            0.0,
            1e-15,
        );
        let salt = PitzerSalt {
            a_phi: 0.39,
            beta0: 0.0765,
            beta1: 0.2664,
            c_phi: 0.00127,
            alpha: 2.0,
            z_m: 1,
            z_x: 1,
            nu_m: 1,
            nu_x: 1,
        };
        close(
            "pitzer at zero",
            pitzer_osmotic_coefficient(&salt, 0.0).unwrap(),
            1.0,
            1e-15,
        );
    });
}

#[test]
fn batch_functions_equal_the_scalar_functions_bit_for_bit() {
    law(
        144,
        [(-3.0, 3.0), (-3.0, 3.0), (0.01, 0.99)],
        |[a, b, x]| {
            let mut out = [Ok([0.0; 2]); 1];
            margules_ln_gamma_batch(&[a], &[b], &[x], &mut out).unwrap();
            let want = margules_ln_gamma(a, b, x).unwrap();
            assert_eq!(out[0].unwrap().map(f64::to_bits), want.map(f64::to_bits));
        },
    );
}
