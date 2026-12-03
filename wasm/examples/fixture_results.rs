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

const FILES: [(&str, &str, bool, bool); 11] = [
    (
        "f64",
        include_str!("../../tests/fixtures/values.tsv"),
        false,
        false,
    ),
    (
        "f32",
        include_str!("../../tests/fixtures/values_f32.tsv"),
        true,
        false,
    ),
    (
        "f64",
        include_str!("../../tests/data/binary_dx.tsv"),
        false,
        true,
    ),
    (
        "f32",
        include_str!("../../tests/data/binary_dx_f32.tsv"),
        true,
        true,
    ),
    (
        "f64",
        include_str!("../../tests/data/nrtl_dn.tsv"),
        false,
        true,
    ),
    (
        "f32",
        include_str!("../../tests/data/nrtl_dn_f32.tsv"),
        true,
        true,
    ),
    (
        "f64",
        include_str!("../../tests/data/regular_dn.tsv"),
        false,
        true,
    ),
    (
        "f32",
        include_str!("../../tests/data/regular_dn_f32.tsv"),
        true,
        true,
    ),
    (
        "f64",
        include_str!("../../tests/data/uniquac_dn.tsv"),
        false,
        true,
    ),
    (
        "f32",
        include_str!("../../tests/data/uniquac_dn_f32.tsv"),
        true,
        true,
    ),
    (
        "f64",
        include_str!("../../tests/fixtures/cases.tsv"),
        false,
        false,
    ),
];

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

fn cases() -> Result<Cases, String> {
    let mut out = Cases::new();
    let text = FILES[10].1;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if let [id, name, values] = f[..] {
            let id = id
                .parse::<usize>()
                .map_err(|e| format!("case {id:?}: {e}"))?;
            out.insert((id, name.to_string()), list(values)?);
        } else {
            return Err(format!("bad case row {line:?}"));
        }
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
        self.cases
            .get(&(self.id, name.to_string()))
            .cloned()
            .unwrap_or_default()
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
            4 | 5 => {
                self.table(&mut o, self.one("n"));
                self.tail(&mut o);
            }
            6 | 7 | 23 => {
                self.table(&mut o, self.one("n"));
                self.list(&mut o, "alpha");
                self.tail(&mut o);
            }
            8 | 9 | 26 => {
                self.list(&mut o, "r");
                self.list(&mut o, "q");
                self.table(&mut o, self.one("n"));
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
                let pm = self
                    .get("pm")
                    .first()
                    .copied()
                    .unwrap_or_else(|| self.one("m"));
                self.table(&mut o, pm);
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
    if v.is_empty() {
        return "-".to_string();
    }
    let mut s = String::new();
    for (i, x) in v.iter().enumerate() {
        let _ = write!(s, "{}{:016x}", if i == 0 { "" } else { "," }, x.to_bits());
    }
    s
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
        for (n, g) in [(1.0_f64, 1.0_f64), (2.0, 2.0), (6.0, 9.0)] {
            let mut out = Vec::new();
            one_call(ty, 18, &[n, g], &mut out).map_err(|e| format!("function 18: {e:?}"))?;
            let _ = writeln!(
                text,
                "R\t{ty}\t18\t0\t{}\t{}\t0\t-",
                hex(&[n, g]),
                hex(&out)
            );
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
    for (ty, file, _, mutated) in FILES.iter().take(10) {
        for line in file.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            let [name, id, t, x, change, error, ..] = f[..] else {
                return Err(format!("bad row {line:?}"));
            };
            let Some(function) = FUNCTION_NAMES.iter().position(|n| n.to_str() == Ok(name)) else {
                return Err(format!("unknown function in {line:?}"));
            };
            let function = u32::try_from(function).map_err(|e| e.to_string())?;
            if (*mutated && change != "-")
                || error == "InvalidInput:work"
                || error == "InvalidInput:out"
            {
                skipped += 1;
                continue;
            }
            let id = id.parse::<usize>().map_err(|e| format!("{line:?}: {e}"))?;
            let x = list(x)?;
            let row = Row {
                cases: &all,
                id,
                t: if t == "-" { f64::NAN } else { num(t)? },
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
            if let Some(seen) = usize::try_from(function).ok().and_then(|i| seen.get_mut(i)) {
                *seen = true;
            }
            let _ = writeln!(
                text,
                "R\t{ty}\t{function}\t{id}\t{}\t{}\t{code}\t{detail}",
                hex(&args),
                hex(&out)
            );
            count += 1;
        }
    }
    count += own_rows(&mut text)?;
    if bad > 0 || seen.iter().any(|s| !s) {
        return Err(format!(
            "{bad} wrong rows; every function seen: {}",
            seen.iter().all(|s| *s)
        ));
    }
    note(&format!(
        "fixture_results: {count} rows, {skipped} rows not stated on the wire"
    ));
    let _ = writeln!(text, "END {count}");
    std::io::stdout()
        .write_all(text.as_bytes())
        .map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            note(&format!("fixture_results: {why}"));
            ExitCode::FAILURE
        }
    }
}
