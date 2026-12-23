//! Writes and checks `tests/data/uncertain_reference_go.tsv`, the table that the Go port (and the
//! other ports) replay. Each row is one output of one `_u` function at one point: the value,
//! the `std_dev`, the warning or the reason it is unavailable (from the `_u` call), and the full
//! gradient (from the `_propagate` call). The inputs are test points; every output is made by
//! the crate. Set `UNCERTAIN_REFERENCE_WRITE=1` to rewrite the file.
use core::fmt::Write;
use ricemath_activity::electrolyte::PitzerSalt;
use ricemath_activity::uncertain::{Measured, Uncertain};
use ricemath_activity::uncertain_binary::*;
use ricemath_activity::uncertain_electrolyte::*;

const PATH: &str = "tests/data/uncertain_reference_go.tsv";
const HEADER: &str =
    "function\toutput\tvalues\tstd_devs\tints\tvalue\tstd_dev\twarning\tunavailable\tgradient\n";

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn list(v: &[f64]) -> String {
    v.iter()
        .map(|x| format!("{x:?}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn row(
    out: &mut String,
    (name, k): (&str, usize),
    (vals, sds): (&[f64], &[f64]),
    ints: &str,
    u: Result<Uncertain<f64>, String>,
    g: Option<Vec<f64>>,
) {
    let (value, sd, warn, un) = match u {
        Ok(r) => (
            format!("{:?}", r.value),
            format!("{:?}", r.std_dev),
            r.warning.map_or("-".to_string(), |w| w.input.to_string()),
            "-".to_string(),
        ),
        Err(reason) => ("NaN".into(), "NaN".into(), "-".into(), reason),
    };
    let grad = g.map_or("-".to_string(), |g| list(&g));
    let _ = writeln!(
        out,
        "{name}\t{k}\t{}\t{}\t{ints}\t{value}\t{sd}\t{warn}\t{un}\t{grad}",
        list(vals),
        list(sds)
    );
}

const BIN: [([f64; 3], [f64; 3]); 7] = [
    ([0.5, 0.8, 0.3], [0.02, 0.03, 0.01]),
    ([1.2, 0.4, 0.55], [0.0, 0.05, 0.02]),
    ([0.5, 0.8, 0.99], [0.02, 0.03, 0.01]),
    ([0.5, 0.8, 0.3], [0.0, 0.0, 0.0]),
    ([0.0, 0.0, 0.4], [0.0, 0.0, 0.05]),
    ([0.0, 0.0, 0.4], [0.1, 0.0, 0.05]),
    ([0.01, 0.02, 0.4], [0.02, 0.02, 0.0]),
];

macro_rules! pair {
    ($out:expr, $name:literal, $u:ident, $p:ident) => {
        for (v, s) in BIN {
            let u = $u(m(v[0], s[0]), m(v[1], s[1]), m(v[2], s[2])).unwrap();
            let p = $p(v, s, None).unwrap();
            for k in 0..2 {
                row(
                    $out,
                    ($name, k),
                    (&v, &s),
                    "-",
                    u[k].map_err(|e| e.reason.to_string()),
                    p[k].map(|x| x.gradient.to_vec()).ok(),
                );
            }
        }
    };
}

macro_rules! one {
    ($out:expr, $name:literal, $u:ident, $p:ident) => {
        for (v, s) in BIN {
            let u = $u(m(v[0], s[0]), m(v[1], s[1]), m(v[2], s[2]));
            let p = $p(v, s, None);
            row(
                $out,
                ($name, 0),
                (&v, &s),
                "-",
                u.map_err(|e| {
                    e.to_string()
                        .trim_start_matches("unavailable: ")
                        .to_string()
                }),
                p.map(|x| x.gradient.to_vec()).ok(),
            );
        }
    };
}

const DH2: [([f64; 2], [f64; 2]); 5] = [
    ([1.17, 0.5], [0.01, 0.02]),
    ([1.17, 0.01], [0.01, 0.02]),
    ([1.17, 0.0], [0.01, 0.0]),
    ([1.17, 0.0], [0.01, 0.02]),
    ([1.17, 0.3], [0.0, 0.0]),
];

macro_rules! dh2 {
    ($out:expr, $name:literal, $u:ident, $p:ident) => {
        for (v, s) in DH2 {
            let u = $u(m(v[0], s[0]), 2, 1, m(v[1], s[1]));
            let p = $p(v, s, 2, 1, None);
            row(
                $out,
                ($name, 0),
                (&v, &s),
                "2,1",
                u.map_err(|e| {
                    e.to_string()
                        .trim_start_matches("unavailable: ")
                        .to_string()
                }),
                p.map(|x| x.gradient.to_vec()).ok(),
            );
        }
    };
}

const EDH: [([f64; 3], [f64; 3]); 4] = [
    ([1.17, 1.5, 0.3], [0.01, 0.1, 0.02]),
    ([1.17, 1.5, 0.01], [0.01, 0.1, 0.02]),
    ([1.17, 1.5, 0.0], [0.01, 0.1, 0.02]),
    ([1.17, 1.5, 0.3], [0.0, 0.0, 0.0]),
];

const PITZER: [([f64; 6], [f64; 6]); 5] = [
    (
        [0.39, 0.0765, 0.2664, 0.00127, 2.0, 0.5],
        [0.01, 0.005, 0.01, 0.0002, 0.1, 0.02],
    ),
    (
        [0.39, 0.0765, 0.2664, 0.00127, 2.0, 0.01],
        [0.0, 0.005, 0.0, 0.0, 0.0, 0.02],
    ),
    (
        [0.39, 0.0765, 0.2664, 0.00127, 2.0, 0.0],
        [0.01, 0.005, 0.01, 0.0002, 0.1, 0.02],
    ),
    (
        [0.39, 0.0765, 0.2664, 0.00127, 2.0, 0.5],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ),
    (
        [0.39, 0.0765, 0.2664, 0.00127, 2.0, 1.5],
        [0.5, 0.0, 0.0, 0.0, 1.0, 0.0],
    ),
];

macro_rules! pitzer {
    ($out:expr, $name:literal, $u:ident, $p:ident) => {
        for (v, s) in PITZER {
            let salt = PitzerSaltU::new_u(&PitzerSalt {
                a_phi: v[0],
                beta0: v[1],
                beta1: v[2],
                c_phi: v[3],
                alpha: v[4],
                z_m: 1,
                z_x: 1,
                nu_m: 1,
                nu_x: 1,
            });
            let salt = PitzerSaltU {
                a_phi: m(v[0], s[0]),
                beta0: m(v[1], s[1]),
                beta1: m(v[2], s[2]),
                c_phi: m(v[3], s[3]),
                alpha: m(v[4], s[4]),
                ..salt
            };
            let u = $u(&salt, m(v[5], s[5]));
            let p = $p(v, s, 1, 1, 1, 1, None);
            row(
                $out,
                ($name, 0),
                (&v, &s),
                "1,1,1,1",
                u.map_err(|e| {
                    e.to_string()
                        .trim_start_matches("unavailable: ")
                        .to_string()
                }),
                p.map(|x| x.gradient.to_vec()).ok(),
            );
        }
    };
}

fn table() -> String {
    let mut o = String::from(HEADER);
    let out = &mut o;
    pair!(
        out,
        "margules_ln_gamma",
        margules_ln_gamma_u,
        margules_ln_gamma_propagate
    );
    one!(
        out,
        "margules_gibbs_excess",
        margules_gibbs_excess_u,
        margules_gibbs_excess_propagate
    );
    pair!(
        out,
        "margules_ln_gamma_dx",
        margules_ln_gamma_dx_u,
        margules_ln_gamma_dx_propagate
    );
    one!(
        out,
        "margules_stability",
        margules_stability_u,
        margules_stability_propagate
    );
    pair!(
        out,
        "van_laar_ln_gamma",
        van_laar_ln_gamma_u,
        van_laar_ln_gamma_propagate
    );
    one!(
        out,
        "van_laar_gibbs_excess",
        van_laar_gibbs_excess_u,
        van_laar_gibbs_excess_propagate
    );
    pair!(
        out,
        "van_laar_ln_gamma_dx",
        van_laar_ln_gamma_dx_u,
        van_laar_ln_gamma_dx_propagate
    );
    one!(
        out,
        "van_laar_stability",
        van_laar_stability_u,
        van_laar_stability_propagate
    );
    table_electrolyte(out);
    o
}

fn table_electrolyte(out: &mut String) {
    dh2!(
        out,
        "dhll_ln_gamma",
        dhll_ln_gamma_u,
        dhll_ln_gamma_propagate
    );
    dh2!(
        out,
        "davies_ln_gamma",
        davies_ln_gamma_u,
        davies_ln_gamma_propagate
    );
    for (v, s) in EDH {
        let u = edh_ln_gamma_u(m(v[0], s[0]), m(v[1], s[1]), 2, 1, m(v[2], s[2]));
        let p = edh_ln_gamma_propagate(v, s, 2, 1, None);
        row(
            out,
            ("edh_ln_gamma", 0),
            (&v, &s),
            "2,1",
            u.map_err(|e| {
                e.to_string()
                    .trim_start_matches("unavailable: ")
                    .to_string()
            }),
            p.map(|x| x.gradient.to_vec()).ok(),
        );
    }
    pitzer!(
        out,
        "pitzer_ln_gamma",
        pitzer_ln_gamma_u,
        pitzer_ln_gamma_propagate
    );
    pitzer!(
        out,
        "pitzer_osmotic_coefficient",
        pitzer_osmotic_coefficient_u,
        pitzer_osmotic_coefficient_propagate
    );
}

#[test]
fn reference_table_matches_the_crate() {
    let t = table();
    if std::env::var("UNCERTAIN_REFERENCE_WRITE").is_ok() {
        std::fs::write(PATH, &t).unwrap();
    }
    let on_disk = std::fs::read_to_string(PATH).unwrap();
    assert_eq!(
        on_disk, t,
        "run with UNCERTAIN_REFERENCE_WRITE=1 to rewrite"
    );
}
