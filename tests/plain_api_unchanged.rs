//! Pins the plain (no uncertainty) API: each public Rust signature, each function of the C
//! header, and the result bits (f64 and f32) of each public scalar function at 3 points.
//!
//! The data is `tests/data/plain_api.txt`. This test only reads it. To write it again after a
//! deliberate change, run this command from the repository root:
//!
//! ```sh
//! cargo test --test plain_api_unchanged -- --ignored --exact print_data --nocapture \
//!   | grep -E '^(sig|hdr|res)[|]' > tests/data/plain_api.txt
//! ```
//!
//! A new function is allowed: the test checks only the pinned lines.
use core::fmt::Write as _;
use ricemath_activity::electrolyte::{
    PitzerSalt, davies_ln_gamma, dhll_ln_gamma, edh_ln_gamma, pitzer_ln_gamma,
    pitzer_osmotic_coefficient,
};
use ricemath_activity::{
    Error, Float, binary, margules_gibbs_excess, margules_ln_gamma, van_laar_gibbs_excess,
    van_laar_ln_gamma,
};
use std::collections::BTreeSet;

const DATA: &str = include_str!("data/plain_api.txt");
const HEADER: &str = include_str!("../capi/include/ricemath_activity.h");

/// Public scalar functions with their points. A point is the list of `f64` inputs.
const BINARY: [&str; 8] = [
    "margules_ln_gamma",
    "margules_gibbs_excess",
    "van_laar_ln_gamma",
    "van_laar_gibbs_excess",
    "margules_ln_gamma_dx",
    "margules_stability",
    "van_laar_ln_gamma_dx",
    "van_laar_stability",
];
const BINARY_POINTS: [[f64; 3]; 3] = [[0.8, 1.2, 0.3], [1.5, 0.6, 0.5], [2.1, 1.7, 0.8]];
const ION_POINTS: [[f64; 5]; 3] = [
    [1.17, 1.5, 1.0, 1.0, 0.01],
    [1.17, 1.5, 2.0, 1.0, 0.1],
    [1.17, 1.5, 2.0, 2.0, 0.5],
];
const PITZER_POINTS: [[f64; 10]; 3] = [
    [0.39, 0.0765, 0.2664, 0.00127, 2.0, 1.0, 1.0, 1.0, 1.0, 0.1],
    [0.39, 0.0765, 0.2664, 0.00127, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0],
    [0.39, 0.3159, 1.614, -0.00034, 2.0, 2.0, 1.0, 1.0, 2.0, 0.5],
];

fn bits<T: Float>(v: T, wide: bool) -> String {
    if wide {
        format!("{:016x}", v.to_f64().to_bits())
    } else {
        format!("{:08x}", <f32 as Float>::from_f64(v.to_f64()).to_bits())
    }
}

fn show<T: Float>(r: Result<T, Error>) -> String {
    match r {
        Ok(v) => format!("ok:{}", bits(v, T::MANTISSA_DIGITS == 53)),
        Err(e) => format!(
            "err:{}",
            format!("{e:?}").split([' ', '{']).next().unwrap_or("")
        ),
    }
}

fn show2<T: Float>(r: Result<[T; 2], Error>) -> String {
    match r {
        Ok([a, b]) => {
            let w = T::MANTISSA_DIGITS == 53;
            format!("ok:{},{}", bits(a, w), bits(b, w))
        }
        Err(e) => format!(
            "err:{}",
            format!("{e:?}").split([' ', '{']).next().unwrap_or("")
        ),
    }
}

fn binary_call<T: Float>(name: &str, p: &[f64]) -> String {
    let [a, b, x] = [p[0], p[1], p[2]].map(T::from_f64);
    match name {
        "margules_ln_gamma" => show2(margules_ln_gamma(a, b, x)),
        "margules_gibbs_excess" => show(margules_gibbs_excess(a, b, x)),
        "van_laar_ln_gamma" => show2(van_laar_ln_gamma(a, b, x)),
        "van_laar_gibbs_excess" => show(van_laar_gibbs_excess(a, b, x)),
        "margules_ln_gamma_dx" => show2(binary::margules_ln_gamma_dx(a, b, x)),
        "margules_stability" => show(binary::margules_stability(a, b, x)),
        "van_laar_ln_gamma_dx" => show2(binary::van_laar_ln_gamma_dx(a, b, x)),
        _ => show(binary::van_laar_stability(a, b, x)),
    }
}

fn ion_call<T: Float>(name: &str, p: &[f64]) -> String {
    let (a, ba, i) = (T::from_f64(p[0]), T::from_f64(p[1]), T::from_f64(p[4]));
    let (zp, zm) = (small(p[2]), small(p[3]));
    match name {
        "dhll_ln_gamma" => show(dhll_ln_gamma(a, zp, zm, i)),
        "edh_ln_gamma" => show(edh_ln_gamma(a, ba, zp, zm, i)),
        _ => show(davies_ln_gamma(a, zp, zm, i)),
    }
}

fn pitzer_call<T: Float>(name: &str, p: &[f64]) -> String {
    let salt = PitzerSalt {
        a_phi: T::from_f64(p[0]),
        beta0: T::from_f64(p[1]),
        beta1: T::from_f64(p[2]),
        c_phi: T::from_f64(p[3]),
        alpha: T::from_f64(p[4]),
        z_m: small(p[5]),
        z_x: small(p[6]),
        nu_m: small(p[7]),
        nu_x: small(p[8]),
    };
    let m = T::from_f64(p[9]);
    if name == "pitzer_ln_gamma" {
        show(pitzer_ln_gamma(&salt, m))
    } else {
        show(pitzer_osmotic_coefficient(&salt, m))
    }
}

/// Every pinned case: (function, type, point index, point text, result text).
fn cases() -> Vec<String> {
    let mut out = Vec::new();
    for wide in [true, false] {
        let ty = if wide { "f64" } else { "f32" };
        let run = |f: &dyn Fn(&str, &[f64]) -> String, names: &[&str], pts: &[&[f64]]| {
            let mut lines = Vec::new();
            for name in names {
                for (k, p) in pts.iter().enumerate() {
                    lines.push(format!("res|{ty}|{name}|{k}|{}", f(name, p)));
                }
            }
            lines
        };
        let bp: Vec<&[f64]> = BINARY_POINTS.iter().map(|p| &p[..]).collect();
        let ip: Vec<&[f64]> = ION_POINTS.iter().map(|p| &p[..]).collect();
        let pp: Vec<&[f64]> = PITZER_POINTS.iter().map(|p| &p[..]).collect();
        let (fb, fi, fp): (BinFn, BinFn, BinFn) = if wide {
            (binary_call::<f64>, ion_call::<f64>, pitzer_call::<f64>)
        } else {
            (binary_call::<f32>, ion_call::<f32>, pitzer_call::<f32>)
        };
        out.extend(run(&fb, &BINARY, &bp));
        out.extend(run(
            &fi,
            &["dhll_ln_gamma", "edh_ln_gamma", "davies_ln_gamma"],
            &ip,
        ));
        out.extend(run(
            &fp,
            &["pitzer_ln_gamma", "pitzer_osmotic_coefficient"],
            &pp,
        ));
    }
    out
}

type BinFn = fn(&str, &[f64]) -> String;

/// Public function signatures of `src/`, one line each: `sig|<file>|<name>|<signature>`.
fn signatures() -> Vec<String> {
    let mut files: Vec<_> = std::fs::read_dir("src")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    let mut out = Vec::new();
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        let file = path.file_name().unwrap().to_string_lossy().into_owned();
        let mut lines = text.lines().map(str::trim);
        while let Some(line) = lines.next() {
            if !(line.starts_with("pub fn ") || line.starts_with("pub const fn ")) {
                continue;
            }
            let mut sig = line.to_string();
            while !sig.ends_with('{') && !sig.ends_with(';') {
                sig.push(' ');
                sig.push_str(lines.next().unwrap());
            }
            let sig = sig
                .trim_end_matches(['{', ';'])
                .trim()
                .replace("( ", "(")
                .replace(", )", ")");
            let name = sig
                .split("fn ")
                .nth(1)
                .unwrap()
                .split(['<', '('])
                .next()
                .unwrap();
            out.push(format!("sig|{file}|{name}|{sig}"));
        }
    }
    out
}

/// C header function declarations: `hdr|<name>|<declaration>`.
fn declarations() -> Vec<String> {
    HEADER
        .lines()
        .filter(|l| l.contains("rm_activity_") && l.ends_with(");") && !l.starts_with("typedef"))
        .map(|l| {
            let name = l
                .split('(')
                .next()
                .unwrap()
                .rsplit([' ', '*'])
                .next()
                .unwrap();
            format!("hdr|{name}|{l}")
        })
        .collect()
}

#[test]
#[ignore = "writes the data on stdout; see the command in the header"]
fn print_data() {
    println!();
    for l in signatures()
        .into_iter()
        .chain(declarations())
        .chain(cases())
    {
        println!("{l}");
    }
}

/// Names the function of a pinned line.
fn function_of(line: &str) -> &str {
    line.split('|')
        .nth(if line.starts_with("hdr") { 1 } else { 2 })
        .unwrap_or("?")
}

fn check(kind: &str, now: Vec<String>) {
    let now: BTreeSet<String> = now.into_iter().collect();
    let mut bad = String::new();
    for line in DATA.lines().filter(|l| l.starts_with(kind)) {
        if !now.contains(line) {
            writeln!(bad, "changed or missing: {} ({line})", function_of(line)).unwrap();
        }
    }
    assert!(bad.is_empty(), "plain API changed:\n{bad}");
}

// Given the pinned Rust signatures, when src/ is read, then each one is still there.
#[test]
fn rust_signatures_are_unchanged() {
    check("sig|", signatures());
}

// Given the pinned C declarations, when the header is read, then each one is still there.
#[test]
fn c_declarations_are_unchanged() {
    check("hdr|", declarations());
}

// Given the pinned result bits, when each scalar function runs, then the bits are the same.
#[test]
fn result_bits_are_unchanged() {
    check("res|", cases());
}

// Given the data, then it holds at least 3 points per scalar function and type, and every
// public scalar function of the pilot set is pinned.
#[test]
fn data_covers_each_scalar_function() {
    for ty in ["f64", "f32"] {
        for name in BINARY
            .iter()
            .chain(&["dhll_ln_gamma", "edh_ln_gamma", "davies_ln_gamma"])
            .chain(&["pitzer_ln_gamma", "pitzer_osmotic_coefficient"])
        {
            let n = DATA
                .lines()
                .filter(|l| l.starts_with(&format!("res|{ty}|{name}|")))
                .count();
            assert!(n >= 3, "{name} {ty}: {n} points");
        }
    }
    assert!(
        DATA.lines()
            .any(|l| l.starts_with("hdr|rm_activity_margules_ln_gamma|"))
    );
    assert!(
        DATA.lines()
            .any(|l| l.starts_with("sig|binary.rs|margules_ln_gamma|"))
    );
    assert!(
        !DATA.contains("err:"),
        "a pinned point must be a normal point"
    );
}

/// A small whole number (a charge or a count) from its `f64` form in a point.
fn small(v: f64) -> u32 {
    (0..=8_u32)
        .find(|k| (f64::from(*k) - v).abs() < 0.5)
        .unwrap()
}

/// All ricemath libraries use one exact version of `libm`: another one makes two libraries unusable together.
#[test]
fn libm_version_is_exact() {
    let manifest = include_str!("../Cargo.toml");
    let line = manifest
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .expect("Cargo.toml has no libm line");
    assert!(
        line.contains("\"=0.2.16\""),
        "libm must be exactly =0.2.16: {line}"
    );
    assert!(
        !line.contains("force-soft-floats"),
        "libm feature force-soft-floats is not allowed: {line}"
    );
}

// not here: error_kind: C-only helper, its codes are tested in the C tests of capi/
// not here: error_kind_name: C-only helper, its text is tested in the C tests of capi/
