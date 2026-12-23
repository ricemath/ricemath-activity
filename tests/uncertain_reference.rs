//! Replay of `tests/data/uncertain_reference.tsv` (made by `tools/oracle/uncertain_reference.py`,
//! mpmath at 50 digits): the gradient, the value and the `std_dev` of each `_propagate` form agree
//! with the reference at a relative tolerance of 1e-9 (f64 forms, no function needs more).

use ricemath_activity::electrolyte::{PitzerSalt, pitzer_osmotic_coefficient};
use ricemath_activity::uncertain::{Propagated, Unavailable, UncertainError};
use ricemath_activity::uncertain_binary::*;
use ricemath_activity::uncertain_electrolyte::*;

const TABLE: &str = include_str!("data/uncertain_reference.tsv");
const SD: f64 = 0.01;
const TOL: f64 = 1e-9;

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

fn near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= TOL * b.abs() + 1e-13, "{what}: {a} vs {b}");
}

fn check<const N: usize>(p: &Propagated<f64, N>, value: f64, grad: &[f64], what: &str) {
    assert_eq!(grad.len(), N);
    near(p.output.value, value, what);
    let mut var = 0.0;
    for (i, g) in grad.iter().enumerate() {
        near(p.gradient[i], *g, what);
        var += (g * SD) * (g * SD);
    }
    near(p.output.std_dev, f64::sqrt(var), what);
}

type PairResult = Result<[Result<Propagated<f64, 3>, Unavailable>; 2], UncertainError>;
type Pair = fn([f64; 3], [f64; 3], Option<&[[f64; 3]; 3]>) -> PairResult;
type One =
    fn([f64; 3], [f64; 3], Option<&[[f64; 3]; 3]>) -> Result<Propagated<f64, 3>, UncertainError>;
type Dh = fn(
    [f64; 2],
    [f64; 2],
    u32,
    u32,
    Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError>;

fn pair(name: &str) -> Option<Pair> {
    Some(match name {
        "margules_ln_gamma" => margules_ln_gamma_propagate::<f64>,
        "margules_ln_gamma_dx" => margules_ln_gamma_dx_propagate::<f64>,
        "van_laar_ln_gamma" => van_laar_ln_gamma_propagate::<f64>,
        "van_laar_ln_gamma_dx" => van_laar_ln_gamma_dx_propagate::<f64>,
        _ => return None,
    })
}

fn one(name: &str) -> Option<One> {
    Some(match name {
        "margules_gibbs_excess" => margules_gibbs_excess_propagate::<f64>,
        "margules_stability" => margules_stability_propagate::<f64>,
        "van_laar_gibbs_excess" => van_laar_gibbs_excess_propagate::<f64>,
        "van_laar_stability" => van_laar_stability_propagate::<f64>,
        _ => return None,
    })
}

fn dh(name: &str) -> Option<Dh> {
    Some(match name {
        "dhll_ln_gamma" => dhll_ln_gamma_propagate::<f64>,
        "davies_ln_gamma" => davies_ln_gamma_propagate::<f64>,
        _ => return None,
    })
}

#[test]
fn reference_table_agrees_with_every_propagate_form() {
    let mut seen = std::collections::BTreeSet::new();
    for line in TABLE.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        let (name, k) = (c[0], c[1].parse::<usize>().unwrap());
        let ints: Vec<u32> = if c[2].is_empty() {
            vec![]
        } else {
            c[2].split(',').map(|v| v.parse().unwrap()).collect()
        };
        let (pt, value, grad) = (list(c[3]), c[4].parse::<f64>().unwrap(), list(c[5]));
        seen.insert(name.to_string());
        if let Some(f) = pair(name) {
            let r = f([pt[0], pt[1], pt[2]], [SD; 3], None).unwrap();
            check(r[k].as_ref().unwrap(), value, &grad, name);
        } else if let Some(f) = one(name) {
            check(
                &f([pt[0], pt[1], pt[2]], [SD; 3], None).unwrap(),
                value,
                &grad,
                name,
            );
        } else if let Some(f) = dh(name) {
            let r = f([pt[0], pt[1]], [SD; 2], ints[0], ints[1], None).unwrap();
            check(&r, value, &grad, name);
        } else if name == "edh_ln_gamma" {
            let r = edh_ln_gamma_propagate([pt[0], pt[1], pt[2]], [SD; 3], ints[0], ints[1], None)
                .unwrap();
            check(&r, value, &grad, name);
        } else {
            let osmotic = name == "pitzer_osmotic_coefficient";
            let v = [pt[0], pt[1], pt[2], pt[3], pt[4], pt[5]];
            let r = if osmotic {
                pitzer_osmotic_coefficient_propagate(
                    v, [SD; 6], ints[0], ints[1], ints[2], ints[3], None,
                )
            } else {
                pitzer_ln_gamma_propagate(v, [SD; 6], ints[0], ints[1], ints[2], ints[3], None)
            }
            .unwrap();
            check(&r, value, &grad, name);
            if osmotic {
                let salt = PitzerSalt {
                    a_phi: pt[0],
                    beta0: pt[1],
                    beta1: pt[2],
                    c_phi: pt[3],
                    alpha: pt[4],
                    z_m: ints[0],
                    z_x: ints[1],
                    nu_m: ints[2],
                    nu_x: ints[3],
                };
                let plain = pitzer_osmotic_coefficient(&salt, pt[5]).unwrap();
                assert_eq!(r.output.value.to_bits(), plain.to_bits());
            }
        }
    }
    assert_eq!(
        seen.len(),
        13,
        "every function with a propagate form is in the table: {seen:?}"
    );
}
