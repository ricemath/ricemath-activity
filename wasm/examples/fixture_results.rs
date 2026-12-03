//! Native results of every fixture row through the numbered wire call (see docs/wasm.md).
//!
//! Stdout has one `R` line per replayed row (tab separated: type, function number, case,
//! arguments, results as 16 hex digits of `to_bits`, status, detail field or `-`) and a last
//! line `END <count>`. A row that the wire cannot state (a mutated argument, or a work or
//! output slice that the module allocates itself) is counted on stderr and has no line.
use core::fmt::Write as _;
use ricemath_activity::Error;
use ricemath_activity_wasm::{FUNCTION_NAMES, Fault, call};
use std::collections::HashMap;
use std::io::Write as _;
use std::process::ExitCode;

type Cases = HashMap<(usize, String), Vec<f64>>;

macro_rules! data {
    ($ty:literal, $p:literal) => {
        ($ty, include_str!(concat!("../../tests/", $p)))
    };
}

/// Fixture files: (type, text). The first two have no mutated arguments.
const FILES: [(&str, &str); 10] = [
    data!("f64", "fixtures/values.tsv"),
    data!("f32", "fixtures/values_f32.tsv"),
    data!("f64", "data/binary_dx.tsv"),
    data!("f32", "data/binary_dx_f32.tsv"),
    data!("f64", "data/nrtl_dn.tsv"),
    data!("f32", "data/nrtl_dn_f32.tsv"),
    data!("f64", "data/regular_dn.tsv"),
    data!("f32", "data/regular_dn_f32.tsv"),
    data!("f64", "data/uniquac_dn.tsv"),
    data!("f32", "data/uniquac_dn_f32.tsv"),
];
const CASES: &str = include_str!("../../tests/fixtures/cases.tsv");

fn note(text: &str) {
    let _ = writeln!(std::io::stderr(), "{text}");
}

fn num(s: &str) -> Result<f64, String> {
    s.parse::<f64>()
        .map_err(|e| format!("bad number {s:?}: {e}"))
}

fn list(s: &str) -> Result<Vec<f64>, String> {
    if s == "-" {
        Ok(Vec::new())
    } else {
        s.split(',').map(num).collect()
    }
}

fn rows(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|l| !l.starts_with('#')).skip(1)
}

fn cases() -> Result<Cases, String> {
    let mut out = Cases::new();
    for line in rows(CASES) {
        let f: Vec<&str> = line.split('\t').collect();
        let [id, name, values] = f[..] else {
            return Err(format!("bad case row {line:?}"));
        };
        let id = id.parse().map_err(|e| format!("case {id:?}: {e}"))?;
        out.insert((id, name.to_string()), list(values)?);
    }
    Ok(out)
}

fn slot(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The arguments of one row, in the wire order of docs/wasm.md.
struct Row<'a> {
    cases: &'a Cases,
    id: usize,
    t: f64,
    x: &'a [f64],
}

impl Row<'_> {
    fn get(&self, name: &str) -> Vec<f64> {
        let key = (self.id, name.to_string());
        self.cases.get(&key).cloned().unwrap_or_default()
    }
    fn one(&self, name: &str) -> f64 {
        self.get(name).first().copied().unwrap_or(f64::NAN)
    }
    fn list(&self, out: &mut Vec<f64>, name: &str) {
        let v = self.get(name);
        out.push(slot(v.len()));
        out.extend(v);
    }
    fn table(&self, out: &mut Vec<f64>, n: f64) {
        out.push(n);
        for name in ["a", "b", "e", "f"] {
            self.list(out, name);
        }
    }
    fn tail(&self, out: &mut Vec<f64>) {
        out.push(self.t);
        out.extend_from_slice(self.x);
    }
    fn args(&self, function: u32) -> Option<Vec<f64>> {
        let mut o = Vec::new();
        match function {
            0..=3 | 19..=22 => o.extend([self.one("a12"), self.one("a21"), *self.x.first()?]),
            4..=9 | 23 | 26 => {
                if matches!(function, 8 | 9 | 26) {
                    self.list(&mut o, "r");
                    self.list(&mut o, "q");
                }
                self.table(&mut o, self.one("n"));
                if matches!(function, 6 | 7 | 23) {
                    self.list(&mut o, "alpha");
                }
                self.tail(&mut o);
            }
            10..=13 | 24 | 25 => {
                self.list(&mut o, "v");
                self.list(&mut o, "delta");
                self.tail(&mut o);
            }
            14..=17 => {
                o.extend([self.one("n"), self.one("m")]);
                for name in ["R", "Q", "main", "nu"] {
                    self.list(&mut o, name);
                }
                let pm = self.get("pm").first().copied();
                self.table(&mut o, pm.unwrap_or_else(|| self.one("m")));
                self.tail(&mut o);
            }
            27 | 28 => {
                self.list(&mut o, "psat");
                o.push(slot(self.x.len()));
                o.extend_from_slice(self.x);
                o.push(0.0);
            }
            _ => return None,
        }
        Some(o)
    }
}

fn hex(v: &[f64]) -> String {
    let p: Vec<String> = v.iter().map(|x| format!("{:016x}", x.to_bits())).collect();
    if p.is_empty() {
        "-".into()
    } else {
        p.join(",")
    }
}

/// The status (kind of the C error code) and the detail field of a core error.
fn status(e: &Error) -> (u32, String) {
    match e {
        Error::InvalidInput { name, .. } => (1, (*name).to_string()),
        Error::NoValue { .. } => (2, "-".to_string()),
        Error::NotConverged { .. } => (3, "-".to_string()),
        _ => (6, "-".to_string()),
    }
}

/// Whether the error column of the row accepts the core error.
fn accepts(want: &str, e: &Error) -> bool {
    match (want.strip_prefix("InvalidInput:"), e) {
        (Some(name), Error::InvalidInput { name: got, .. }) => name == *got,
        (None, Error::NoValue { .. }) => want == "NoValue",
        _ => false,
    }
}

fn one_call(ty: &str, function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if ty == "f32" {
        call::<f32>(function, args, out)
    } else {
        call::<f64>(function, args, out)
    }
}

/// The function 18 has no fixture row: three calls of its own, from the sizes of the cases.
fn own_rows(text: &mut String) -> Result<usize, String> {
    let mut count = 0;
    for ty in ["f64", "f32"] {
        for (n, g) in [(1.0, 1.0), (2.0, 2.0), (6.0, 9.0)] {
            let mut out = Vec::new();
            one_call(ty, 18, &[n, g], &mut out).map_err(|e| format!("function 18: {e:?}"))?;
            let _ = writeln!(text, "R\t{ty}\t18\t0\t{}\t{}\t0\t-", hex(&[n, g]), hex(&out));
            count += 1;
        }
    }
    Ok(count)
}

fn run() -> Result<(), String> {
    let all = cases()?;
    let mut text = String::new();
    let (mut count, mut skipped, mut bad) = (0_usize, 0_usize, 0_usize);
    let mut seen = [false; 29];
    seen[18] = true;
    for (k, (ty, file)) in FILES.iter().enumerate() {
        for line in rows(file) {
            let f: Vec<&str> = line.split('\t').collect();
            let [name, id, t, x, change, error, ..] = f[..] else {
                return Err(format!("bad row {line:?}"));
            };
            let function = FUNCTION_NAMES.iter().position(|n| n.to_str() == Ok(name));
            let function = function.ok_or_else(|| format!("unknown function in {line:?}"))?;
            let function = u32::try_from(function).map_err(|e| e.to_string())?;
            let own_slice = error == "InvalidInput:work" || error == "InvalidInput:out";
            if (k >= 2 && change != "-") || own_slice {
                skipped += 1;
                continue;
            }
            let id = id.parse::<usize>().map_err(|e| format!("{line:?}: {e}"))?;
            let x = list(x)?;
            let t = if t == "-" { f64::NAN } else { num(t)? };
            let row = Row {
                cases: &all,
                id,
                t,
                x: &x,
            };
            let args = row
                .args(function)
                .ok_or_else(|| format!("no arguments for {line:?}"))?;
            let mut out = Vec::new();
            let result = one_call(ty, function, &args, &mut out);
            let (code, detail) = match &result {
                Ok(()) => (0, "-".to_string()),
                Err(Fault::Core(e)) => status(e),
                // An error row with a wrong count of values (a composition longer than n)
                // cannot reach the core through the wire: the wire count check comes first.
                Err(Fault::BadCall(_)) if error != "-" => {
                    skipped += 1;
                    continue;
                }
                Err(Fault::BadCall(why)) => return Err(format!("BadCall ({why}): {line:?}")),
            };
            let fine = matches!(function, 27 | 28)
                || match (&result, error) {
                    (Ok(()), "-") => true,
                    (Err(Fault::Core(e)), want) if want != "-" => accepts(want, e),
                    _ => false,
                };
            if !fine {
                bad += 1;
                note(&format!("wrong status {code} {detail} for {line:?}"));
            }
            seen[usize::try_from(function).unwrap_or(0)] = true;
            let (a, r) = (hex(&args), hex(&out));
            let _ = writeln!(text, "R\t{ty}\t{function}\t{id}\t{a}\t{r}\t{code}\t{detail}");
            count += 1;
        }
    }
    count += own_rows(&mut text)?;
    if bad > 0 || seen.iter().any(|s| !s) {
        return Err(format!("{bad} wrong rows; a function has no row"));
    }
    note(&format!("fixture_results: {count} rows, {skipped} rows not stated on the wire"));
    let _ = writeln!(text, "END {count}");
    std::io::stdout().write_all(text.as_bytes()).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    run().map_or_else(
        |why| {
            note(&format!("fixture_results: {why}"));
            ExitCode::FAILURE
        },
        |()| ExitCode::SUCCESS,
    )
}
