//! Numbered WebAssembly calls; see docs/wasm.md for the wire format.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_activity::{
    Error, Float, Groups, Interaction, binary, derivatives_n, derivatives_t, electrolyte, nrtl,
    regular, unifac, unifac_derivatives, unifac_dortmund, uniquac, vle, wilson,
};
use ricemath_activity_capi::{self as capi, RmActivityErrorDetail};
pub mod uncertain;
/// Malformed wire call.
pub const RM_ACTIVITY_WASM_BAD_CALL: i32 = 100;
const MAX: usize = 16_777_216;
/// Stable function numbers, preserving the current C export order first.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 47] = [
    c"margules_ln_gamma", c"margules_gibbs_excess", c"van_laar_ln_gamma",
    c"van_laar_gibbs_excess", c"wilson_ln_gamma", c"wilson_gibbs_excess",
    c"nrtl_ln_gamma", c"nrtl_gibbs_excess", c"uniquac_ln_gamma",
    c"uniquac_gibbs_excess", c"regular_ln_gamma", c"regular_gibbs_excess",
    c"regular_flory_huggins_ln_gamma", c"regular_flory_huggins_gibbs_excess", c"unifac_ln_gamma",
    c"unifac_gibbs_excess", c"unifac_dortmund_ln_gamma", c"unifac_dortmund_gibbs_excess",
    c"unifac_work_len", c"margules_ln_gamma_dx", c"margules_stability",
    c"van_laar_ln_gamma_dx", c"van_laar_stability", c"nrtl_ln_gamma_dn",
    c"regular_ln_gamma_dn", c"regular_flory_huggins_ln_gamma_dn", c"uniquac_ln_gamma_dn",
    c"bubble_pressure", c"dew_pressure", c"dhll_ln_gamma", c"edh_ln_gamma",
    c"davies_ln_gamma", c"pitzer_ln_gamma", c"pitzer_osmotic_coefficient",
    c"wilson_ln_gamma_dt", c"wilson_excess_enthalpy", c"nrtl_ln_gamma_dt",
    c"nrtl_excess_enthalpy", c"uniquac_ln_gamma_dt", c"uniquac_excess_enthalpy",
    c"wilson_ln_gamma_dn", c"unifac_ln_gamma_dt", c"unifac_excess_enthalpy",
    c"unifac_ln_gamma_dn", c"unifac_dortmund_ln_gamma_dt", c"unifac_dortmund_excess_enthalpy",
    c"unifac_dortmund_ln_gamma_dn",
];
/// Wire error or unchanged core error.
#[derive(Debug)]
pub enum Fault {
    /// Invalid count, number or encoding.
    BadCall(&'static str),
    /// Model validation or computation error.
    Core(Error),
}
#[rustfmt::skip]
impl From<Error> for Fault { fn from(e: Error) -> Self { Self::Core(e) } }
#[rustfmt::skip]
fn bad() -> Fault { Fault::BadCall("invalid argument list") }
struct Reader<'a>(&'a [f64]);
#[rustfmt::skip]
impl Reader<'_> {
    fn scalar<T: Float>(&mut self) -> Result<T, Fault> { let (v, rest) = self.0.split_first().ok_or_else(bad)?; self.0 = rest; Ok(T::from_f64(*v)) }
    fn integer(&mut self) -> Result<usize, Fault> { let value = self.scalar::<f64>()?; let n = value.to_string().parse::<usize>().map_err(|_| bad())?; if n > MAX { return Err(bad()); } Ok(n) }
    fn slice<T: Float>(&mut self) -> Result<Vec<T>, Fault> { let n = self.integer()?; let (v, rest) = self.0.split_at_checked(n).ok_or_else(bad)?; self.0 = rest; Ok(convert(v)) }
    fn tail<T: Float>(&mut self, n: usize) -> Result<Vec<T>, Fault> { if self.0.len() != n { return Err(bad()); } let v = convert(self.0); self.0 = &[]; Ok(v) } }
#[rustfmt::skip]
fn wide(value: f64) -> Result<usize, Fault> {
    if let Ok(n) = value.to_string().parse::<usize>() { return Ok(n); }
    let n = value.to_bits();
    if n <= (1_u64 << 53) { return Err(bad()); }
    usize::try_from(n).map_err(|_| bad())
}
#[rustfmt::skip]
fn integer_result(value: usize) -> Result<f64, Fault> {
    let n = u64::try_from(value).map_err(|_| bad())?;
    if n > (1_u64 << 53) { return Ok(f64::from_bits(n)); }
    value.to_string().parse().map_err(|_| bad())
}
fn convert<T: Float>(v: &[f64]) -> Vec<T> {
    v.iter().copied().map(T::from_f64).collect()
}
fn bounded(n: usize, m: usize) -> Result<usize, Fault> {
    n.checked_mul(m).filter(|v| *v <= MAX).ok_or_else(bad)
}
#[rustfmt::skip]
macro_rules! table { ($reader:ident, $table:ident) => { let n = $reader.integer()?; n.checked_mul(n).ok_or_else(bad)?; let [a, b, e, f] = [ $reader.slice::<T>()?, $reader.slice()?, $reader.slice()?, $reader.slice()?, ]; let $table = Interaction::new(n, &a, &b, &e, &f)?; }; }
#[rustfmt::skip]
macro_rules! result { ($out:ident, $value:expr) => { $out.extend($value.into_iter().map(Float::to_f64)) }; }
/// Call a numbered function with owned scratch space and no model equations.
/// # Errors
/// Returns `BadCall` for malformed wire data, otherwise the original core error.
#[rustfmt::skip]
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> { out.clear(); if args.len() > MAX || (matches!(function, 0..=3 | 19..=22) && args.len() != 3) || (function == 18 && args.len() != 2) { return Err(bad()); } let mut r = Reader(args); let mut values = Vec::new(); dispatch::<T>(function, &mut r, &mut values)?; if !r.0.is_empty() { return Err(bad()); } *out = values; Ok(()) }
#[rustfmt::skip]
fn dispatch<T: Float>(function: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        0 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); result!(out, binary::margules_ln_gamma(a,b,x)?); }
        1 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); out.push(binary::margules_gibbs_excess(a,b,x)?.to_f64()); }
        2 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); result!(out, binary::van_laar_ln_gamma(a,b,x)?); }
        3 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); out.push(binary::van_laar_gibbs_excess(a,b,x)?.to_f64()); }
        4 => { table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; let n = model.count(); let mut work = vec![0.0; n]; let mut values = vec![T::from_f64(0.0); n]; wilson::wilson_ln_gamma(&model,t,&x,&mut work,&mut values)?; result!(out, values); }
        5 => { table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; out.push(wilson::wilson_gibbs_excess(&model,t,&x)?.to_f64()); }
        6 => { table!(r, model); let alpha = r.slice::<T>()?; let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; let n = model.count(); let mut work = vec![0.0; bounded(n, 2)?]; let mut values = vec![T::from_f64(0.0); n]; nrtl::nrtl_ln_gamma(&model,&alpha,t,&x,&mut work,&mut values)?; result!(out, values); }
        7 => { table!(r, model); let alpha = r.slice::<T>()?; let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; out.push(nrtl::nrtl_gibbs_excess(&model,&alpha,t,&x)?.to_f64()); }
        8 => { let (v,q) = (r.slice::<T>()?, r.slice::<T>()?); table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; let n = model.count(); let mut work = vec![0.0; n]; let mut values = vec![T::from_f64(0.0); n]; uniquac::uniquac_ln_gamma(&v,&q,&model,t,&x,&mut work,&mut values)?; result!(out, values); }
        9 => { let (v,q) = (r.slice::<T>()?, r.slice::<T>()?); table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; out.push(uniquac::uniquac_gibbs_excess(&v,&q,&model,t,&x)?.to_f64()); }
        10 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(v.len())?; let n = v.len(); let mut values = vec![T::from_f64(0.0); n]; regular::regular_ln_gamma(&v,&d,t,&x,&mut values)?; result!(out, values); }
        11 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(v.len())?; out.push(regular::regular_gibbs_excess(&v,&d,t,&x)?.to_f64()); }
        12 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(v.len())?; let n = v.len(); let mut values = vec![T::from_f64(0.0); n]; regular::regular_flory_huggins_ln_gamma(&v,&d,t,&x,&mut values)?; result!(out, values); }
        13 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(v.len())?; out.push(regular::regular_flory_huggins_gibbs_excess(&v,&d,t,&x)?.to_f64()); }
        14 => { let (n,m) = (r.integer()?,r.integer()?); let (v,q) = (r.slice::<T>()?,r.slice::<T>()?); let main = r.slice::<f64>()?.iter().map(|v| Reader(&[*v]).integer()).collect::<Result<Vec<_>,_>>()?; let nu = r.slice::<T>()?; bounded(n,v.len())?; let groups = Groups::new(n,m,&v,&q,&main,&nu)?; table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(groups.components())?; let n = groups.components(); let mut work = vec![0.0; unifac::unifac_work_len(n,v.len())]; let mut values = vec![T::from_f64(0.0); n]; unifac::unifac_ln_gamma(&groups,&model,t,&x,&mut work,&mut values)?; result!(out, values); }
        15 => { let (n,m) = (r.integer()?,r.integer()?); let (v,q) = (r.slice::<T>()?,r.slice::<T>()?); let main = r.slice::<f64>()?.iter().map(|v| Reader(&[*v]).integer()).collect::<Result<Vec<_>,_>>()?; let nu = r.slice::<T>()?; bounded(n,v.len())?; let groups = Groups::new(n,m,&v,&q,&main,&nu)?; table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(groups.components())?; let n = groups.components(); let mut work = vec![0.0; unifac::unifac_work_len(n,v.len())]; out.push(unifac::unifac_gibbs_excess(&groups,&model,t,&x,&mut work)?.to_f64()); }
        16 => { let (n,m) = (r.integer()?,r.integer()?); let (v,q) = (r.slice::<T>()?,r.slice::<T>()?); let main = r.slice::<f64>()?.iter().map(|v| Reader(&[*v]).integer()).collect::<Result<Vec<_>,_>>()?; let nu = r.slice::<T>()?; bounded(n,v.len())?; let groups = Groups::new(n,m,&v,&q,&main,&nu)?; table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(groups.components())?; let n = groups.components(); let mut work = vec![0.0; unifac::unifac_work_len(n,v.len())]; let mut values = vec![T::from_f64(0.0); n]; unifac_dortmund::unifac_dortmund_ln_gamma(&groups,&model,t,&x,&mut work,&mut values)?; result!(out, values); }
        17 => { let (n,m) = (r.integer()?,r.integer()?); let (v,q) = (r.slice::<T>()?,r.slice::<T>()?); let main = r.slice::<f64>()?.iter().map(|v| Reader(&[*v]).integer()).collect::<Result<Vec<_>,_>>()?; let nu = r.slice::<T>()?; bounded(n,v.len())?; let groups = Groups::new(n,m,&v,&q,&main,&nu)?; table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(groups.components())?; let n = groups.components(); let mut work = vec![0.0; unifac::unifac_work_len(n,v.len())]; out.push(unifac_dortmund::unifac_dortmund_gibbs_excess(&groups,&model,t,&x,&mut work)?.to_f64()); }
        18 => { let (n,g) = (wide(r.scalar::<f64>()?)?, wide(r.scalar::<f64>()?)?); g.checked_mul(3).and_then(|v| v.checked_add(n)).ok_or_else(bad)?; out.push(integer_result(unifac::unifac_work_len(n,g))?); }
        19 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); result!(out, binary::margules_ln_gamma_dx(a,b,x)?); }
        20 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); out.push(binary::margules_stability(a,b,x)?.to_f64()); }
        21 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); result!(out, binary::van_laar_ln_gamma_dx(a,b,x)?); }
        22 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); out.push(binary::van_laar_stability(a,b,x)?.to_f64()); }
        23 => { table!(r, model); let alpha = r.slice::<T>()?; let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; let n = model.count(); let mut work = vec![0.0; bounded(n, 2)?]; let mut values = vec![T::from_f64(0.0); bounded(n,n)?]; nrtl::nrtl_ln_gamma_dn(&model,&alpha,t,&x,&mut work,&mut values)?; result!(out, values); }
        24 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(v.len())?; let n = v.len(); let mut values = vec![T::from_f64(0.0); bounded(n,n)?]; regular::regular_ln_gamma_dn(&v,&d,t,&x,&mut values)?; result!(out, values); }
        25 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(v.len())?; let n = v.len(); let mut values = vec![T::from_f64(0.0); bounded(n,n)?]; regular::regular_flory_huggins_ln_gamma_dn(&v,&d,t,&x,&mut values)?; result!(out, values); }
        26 => { let (v,q) = (r.slice::<T>()?, r.slice::<T>()?); table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; let n = model.count(); let mut work = vec![0.0; n]; let mut values = vec![T::from_f64(0.0); bounded(n,n)?]; uniquac::uniquac_ln_gamma_dn(&v,&q,&model,t,&x,&mut work,&mut values)?; result!(out, values); }
        27 => { let psat = r.slice::<T>()?; let x = r.slice::<T>()?; let slot = u32::try_from(r.integer()?).map_err(|_| bad())?; if x.len() != psat.len() { return Err(bad()); } let n = psat.len(); let mut values = vec![T::from_f64(0.0); n]; out.push(vle::bubble_pressure(&psat,&x,|x,lg| callback(slot,x,lg),&mut values)?.to_f64()); result!(out, values); }
        28 => { let psat = r.slice::<T>()?; let x = r.slice::<T>()?; let slot = u32::try_from(r.integer()?).map_err(|_| bad())?; if x.len() != psat.len() { return Err(bad()); } let n = psat.len(); let mut values = vec![T::from_f64(0.0); n]; let mut work = vec![T::from_f64(0.0);n]; out.push(vle::dew_pressure(&psat,&x,|x,lg| callback(slot,x,lg),&mut work,&mut values)?.to_f64()); result!(out, values); }
        34 | 40 => { table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; let n = model.count(); let mut work = vec![0.0; if function == 34 { bounded(n, 4)? } else { n }]; let mut values = vec![T::from_f64(0.0); if function == 34 { n } else { bounded(n, n)? }]; if function == 34 { derivatives_t::wilson_ln_gamma_dt(&model,t,&x,&mut work,&mut values)?; } else { derivatives_n::wilson_ln_gamma_dn(&model,t,&x,&mut work,&mut values)?; } result!(out, values); }
        35 => { table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; let mut work = vec![0.0; bounded(model.count(), 4)?]; out.push(derivatives_t::wilson_excess_enthalpy(&model,t,&x,&mut work)?.to_f64()); }
        36 | 37 => { table!(r, model); let alpha = r.slice::<T>()?; let alpha_dt = r.slice::<T>()?; let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; let n = model.count(); let mut work = vec![0.0; bounded(n, 4)?]; if function == 37 { out.push(derivatives_t::nrtl_excess_enthalpy(&model,&alpha,&alpha_dt,t,&x,&mut work)?.to_f64()); } else { let mut values = vec![T::from_f64(0.0); n]; derivatives_t::nrtl_ln_gamma_dt(&model,&alpha,&alpha_dt,t,&x,&mut work,&mut values)?; result!(out, values); } }
        38 | 39 => { let (v,q) = (r.slice::<T>()?, r.slice::<T>()?); table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(model.count())?; let n = model.count(); let mut work = vec![0.0; bounded(n, 4)?]; if function == 39 { out.push(derivatives_t::uniquac_excess_enthalpy(&v,&q,&model,t,&x,&mut work)?.to_f64()); } else { let mut values = vec![T::from_f64(0.0); n]; derivatives_t::uniquac_ln_gamma_dt(&v,&q,&model,t,&x,&mut work,&mut values)?; result!(out, values); } }
        41..=46 => { let (n,m) = (r.integer()?,r.integer()?); let (v,q) = (r.slice::<T>()?,r.slice::<T>()?); let main = r.slice::<f64>()?.iter().map(|v| Reader(&[*v]).integer()).collect::<Result<Vec<_>,_>>()?; let nu = r.slice::<T>()?; bounded(n,v.len())?; let groups = Groups::new(n,m,&v,&q,&main,&nu)?; table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(groups.components())?; let n = groups.components(); let dn = matches!(function, 43 | 46); let mut work = vec![0.0; bounded(v.len(), if dn { 6 } else { 7 })?]; if matches!(function, 42 | 45) { let h = if function == 42 { unifac_derivatives::unifac_excess_enthalpy(&groups,&model,t,&x,&mut work)? } else { unifac_derivatives::unifac_dortmund_excess_enthalpy(&groups,&model,t,&x,&mut work)? }; out.push(h.to_f64()); } else { let mut values = vec![T::from_f64(0.0); if dn { bounded(n,n)? } else { n }]; match function { 41 => unifac_derivatives::unifac_ln_gamma_dt(&groups,&model,t,&x,&mut work,&mut values)?, 43 => unifac_derivatives::unifac_ln_gamma_dn(&groups,&model,t,&x,&mut work,&mut values)?, 44 => unifac_derivatives::unifac_dortmund_ln_gamma_dt(&groups,&model,t,&x,&mut work,&mut values)?, _ => unifac_derivatives::unifac_dortmund_ln_gamma_dn(&groups,&model,t,&x,&mut work,&mut values)? } result!(out, values); } }
        29..=33 => out.push(electrolyte_call::<T>(function, r)?.to_f64()),
        _ => return Err(bad()),
    }
    Ok(())
}
/// A charge or ion count: a whole `u32`, with the error of the C library.
fn count<T: Float>(name: &'static str, r: &mut Reader<'_>) -> Result<u32, Fault> {
    let value = r.scalar::<T>()?.to_f64().to_string();
    value.parse::<u32>().map_err(|_| {
        Fault::Core(Error::InvalidInput {
            name,
            reason: "a whole number from 0 to 4294967295",
        })
    })
}
/// Functions 29 to 33: one scalar result each.
#[rustfmt::skip]
fn electrolyte_call<T: Float>(function: u32, r: &mut Reader<'_>) -> Result<T, Fault> {
    Ok(match function {
        29 | 31 => { let a = r.scalar::<T>()?; let (zp, zm) = (count::<T>("z_plus", r)?, count::<T>("z_minus", r)?); let i = r.scalar::<T>()?; if function == 29 { electrolyte::dhll_ln_gamma(a, zp, zm, i)? } else { electrolyte::davies_ln_gamma(a, zp, zm, i)? } }
        30 => { let (a, ba) = (r.scalar::<T>()?, r.scalar::<T>()?); let (zp, zm) = (count::<T>("z_plus", r)?, count::<T>("z_minus", r)?); electrolyte::edh_ln_gamma(a, ba, zp, zm, r.scalar::<T>()?)? }
        _ => {
            let (a_phi, beta0, beta1, c_phi, alpha) = (r.scalar::<T>()?, r.scalar::<T>()?, r.scalar::<T>()?, r.scalar::<T>()?, r.scalar::<T>()?);
            let salt = electrolyte::PitzerSalt { a_phi, beta0, beta1, c_phi, alpha, z_m: count::<T>("z_m", r)?, z_x: count::<T>("z_x", r)?, nu_m: count::<T>("nu_m", r)?, nu_x: count::<T>("nu_x", r)? };
            let molality = r.scalar::<T>()?;
            if function == 32 { electrolyte::pitzer_ln_gamma(&salt, molality)? } else { electrolyte::pitzer_osmotic_coefficient(&salt, molality)? }
        }
    })
}
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
// SAFETY: the synchronous host import obeys the callback frame contract below.
unsafe extern "C" {
    fn rm_activity_host_call(slot: u32, x: f64) -> f64;
}
#[rustfmt::skip]
fn callback<T: Float>(slot: u32, x: &[T], lg: &mut [T]) -> Result<(), Error> { let mut frame = vec![0.0; 1 + x.len() + lg.len()]; if let Some(n) = frame.first_mut() { *n = f64::from(u32::try_from(x.len()).unwrap_or(0)); } for (v, x) in frame.iter_mut().skip(1).zip(x) { *v = x.to_f64(); }
    #[cfg(target_arch = "wasm32")]
    // SAFETY: the host reads the frame and writes its output half during this call only.
let status = unsafe { rm_activity_host_call(slot, f64::from(address(frame.as_ptr()))) };
    #[cfg(not(target_arch = "wasm32"))]
let status = { let _ = slot; if cfg!(test) { 0.0 } else { f64::NAN } }; if status != 0.0 { return Err(Error::NoValue { reason: "host callback failed", }); } for (v, value) in lg.iter_mut().zip(frame.iter().skip(1 + x.len())) { *v = T::from_f64(*value); } Ok(()) }
#[rustfmt::skip]
const ZERO: RmActivityErrorDetail = RmActivityErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128], };
#[rustfmt::skip]
struct State { args: Vec<f64>, out: Vec<f64>, detail: RmActivityErrorDetail, }
std::thread_local! { static STATE: RefCell<State> = const { RefCell::new(State { args:Vec::new(), out:Vec::new(), detail:ZERO }) }; }
#[rustfmt::skip]
fn parameters(function: u32) -> &'static [&'static [&'static str]] { match function { 0..=3 | 19..=22 => &[&["a12"], &["a21"], &["x1"], &["out"]], 4..=9 | 14..=17 | 23 | 26 | 34 | 35 | 38 | 39 | 40 | 41..=46 => &[ &[ "lambda", "model", "n", "m", "a", "b", "e", "f", "alpha", "r", "q", "main", "nu", "psi", ], &["t"], &["x"], &["x_len"], &["work"], &["work_len"], &["out"], ], 36 | 37 => &[ &[ "lambda", "model", "n", "m", "a", "b", "e", "f", "alpha", "r", "q", "main", "nu", "psi", ], &["t"], &["x"], &["x_len"], &["alpha_dt"], &["alpha_dt_len"], &["work"], &["work_len"], &["out"], ], 10..=13 | 24..=25 => &[ &["model", "v", "delta"], &["t"], &["x"], &["x_len"], &["out"], ], 29 | 31 => &[&["a"], &["z_plus"], &["z_minus"], &["ionic_strength"], &["out"]], 30 => &[&["a"], &["ba"], &["z_plus"], &["z_minus"], &["ionic_strength"], &["out"]], 32 | 33 => &[&["a_phi"], &["beta0"], &["beta1"], &["c_phi"], &["alpha"], &["z_m"], &["z_x"], &["nu_m"], &["nu_x"], &["molality"], &["out"]], _ =>&[&["psat"], &["x", "y"], &["ln_gamma"], &["work"], &["out"]], } }
#[rustfmt::skip]
fn run<T: Float>(function: u32) -> i32 { let args = STATE.with(|s| core::mem::take(&mut s.borrow_mut().args)); let mut out = Vec::new(); let detail = match call::<T>(function, &args, &mut out) { Ok(()) => ZERO, Err(Fault::Core(e)) => capi::fault_of(&e, parameters(function)).detail(), Err(Fault::BadCall(_)) => RmActivityErrorDetail { code: RM_ACTIVITY_WASM_BAD_CALL, ..ZERO }, }; let code = detail.code; STATE.with(|s| *s.borrow_mut() = State { args, out, detail }); code }
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr as usize).unwrap_or(0)
}
macro_rules! export {
    ($name:ident($($arg:ident: $kind:ty),*) -> $ret:ty, $body:expr) => {
        /// WebAssembly ABI export; see docs/wasm.md for lifetime and call rules.
        // SAFETY: unique symbol with the documented C ABI.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg:$kind),*) -> $ret { $body }
    };
}
#[rustfmt::skip]
export!( rm_activity_wasm_args(count: u32) -> u32, STATE.with(|s| { let mut s = s.borrow_mut(); s.out.clear(); s.detail = ZERO; let count = usize::try_from(count).unwrap_or(usize::MAX); s.args.clear(); if count > MAX { s.detail.code = RM_ACTIVITY_WASM_BAD_CALL; return 0; } s.args.resize(count, 0.0); address(s.args.as_ptr()) }) );
#[rustfmt::skip]
export!(rm_activity_wasm_call(function:u32) -> i32, run::<f64>(function));
#[rustfmt::skip]
export!(rm_activity_wasm_call_f32(function:u32) -> i32, run::<f32>(function));
#[rustfmt::skip]
export!(rm_activity_wasm_result_ptr() -> u32, STATE.with(|s| address(s.borrow().out.as_ptr())));
#[rustfmt::skip]
export!(rm_activity_wasm_result_len() -> u32, STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0)));
#[rustfmt::skip]
export!(rm_activity_wasm_error_ptr() -> u32, STATE.with(|s| address(core::ptr::from_ref(&s.borrow().detail))));
#[rustfmt::skip]
export!(rm_activity_wasm_function_count() -> u32, 47);
#[rustfmt::skip]
export!( rm_activity_wasm_function_name(function: u32) -> u32, FUNCTION_NAMES .get(usize::try_from(function).unwrap_or(usize::MAX)) .map_or(0, |s| address(s.as_ptr())) );
#[rustfmt::skip]
export!( rm_activity_wasm_status_name(status: i32) -> u32, if status == RM_ACTIVITY_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(capi::rm_activity_error_kind_name( capi::rm_activity_error_kind(status), )) } );
#[rustfmt::skip]
export!(rm_activity_wasm_version() -> u32, address(capi::rm_activity_version()));
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    #[test]
    fn bad_calls_clear_results() {
        for (f, a) in [(0, vec![]), (47, vec![1.0; 3]), (0, vec![1.0; 4])] {
            STATE.with(|s| s.borrow_mut().args = a);
            assert_eq!(run::<f64>(f), RM_ACTIVITY_WASM_BAD_CALL);
            STATE.with(|s| assert_eq!(s.borrow().out.len(), 0));
        }
    }
    #[test]
    fn names_follow_c_exports() { let source = include_str!("../../capi/src/lib.rs"); let names: Vec<_> = source .lines() .filter(|s| s.starts_with("export!(\"")) .take(18).map(|s| { s.split("rm_activity_") .nth(1) .unwrap() .split(',') .next() .unwrap() }) .chain(core::iter::once("unifac_work_len")) .collect(); assert_eq!(FUNCTION_NAMES.len(), 47); for (actual, expected) in FUNCTION_NAMES.iter().zip(&names) { assert_eq!(actual.to_str().unwrap(), *expected); } }
    fn check<T: Float>(function: u32, args: &[f64], expected: &[T]) { let mut actual = vec![]; call::<T>(function, args, &mut actual).unwrap(); assert_eq!( actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected .iter() .map(|v| v.to_f64().to_bits()) .collect::<Vec<_>>(), "function {function}" ); }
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
        check::<T>(0, &[0.7, 1.3, 0.3], &binary::margules_ln_gamma(a,b,z).unwrap());
        check::<T>(1, &[0.7, 1.3, 0.3], &[binary::margules_gibbs_excess(a,b,z).unwrap()]);
        check::<T>(2, &[0.7, 1.3, 0.3], &binary::van_laar_ln_gamma(a,b,z).unwrap());
        check::<T>(3, &[0.7, 1.3, 0.3], &[binary::van_laar_gibbs_excess(a,b,z).unwrap()]);
        check::<T>(4, &[table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &{ let mut expected = vec![T::from_f64(0.0);2]; wilson::wilson_ln_gamma(&interaction,t,&x,&mut work,&mut expected).unwrap(); expected });
        check::<T>(5, &[table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &[wilson::wilson_gibbs_excess(&interaction,t,&x).unwrap()]);
        check::<T>(6, &[table_wire.as_slice(), &[4.0, 0.0, 0.3, 0.3, 0.0, 310.1, 0.3, 0.7]].concat(), &{ let mut expected = vec![T::from_f64(0.0);2]; nrtl::nrtl_ln_gamma(&interaction,&alpha,t,&x,&mut work,&mut expected).unwrap(); expected });
        check::<T>(7, &[table_wire.as_slice(), &[4.0, 0.0, 0.3, 0.3, 0.0, 310.1, 0.3, 0.7]].concat(), &[nrtl::nrtl_gibbs_excess(&interaction,&alpha,t,&x).unwrap()]);
        check::<T>(8, &[&[2.0, 1.1, 1.7, 2.0, 0.9, 1.3][..], table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &{ let mut expected = vec![T::from_f64(0.0);2]; uniquac::uniquac_ln_gamma(&r,&q,&interaction,t,&x,&mut work,&mut expected).unwrap(); expected });
        check::<T>(9, &[&[2.0, 1.1, 1.7, 2.0, 0.9, 1.3][..], table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &[uniquac::uniquac_gibbs_excess(&r,&q,&interaction,t,&x).unwrap()]);
        check::<T>(10, &[2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &{ let mut expected = vec![T::from_f64(0.0);2]; regular::regular_ln_gamma(&v,&delta,t,&x,&mut expected).unwrap(); expected });
        check::<T>(11, &[2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &[regular::regular_gibbs_excess(&v,&delta,t,&x).unwrap()]);
        check::<T>(12, &[2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &{ let mut expected = vec![T::from_f64(0.0);2]; regular::regular_flory_huggins_ln_gamma(&v,&delta,t,&x,&mut expected).unwrap(); expected });
        check::<T>(13, &[2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &[regular::regular_flory_huggins_gibbs_excess(&v,&delta,t,&x).unwrap()]);
        check::<T>(14, &[groups_wire.as_slice(), table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &{ let mut expected = vec![T::from_f64(0.0);2]; unifac::unifac_ln_gamma(&groups,&interaction,t,&x,&mut work,&mut expected).unwrap(); expected });
        check::<T>(15, &[groups_wire.as_slice(), table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &[unifac::unifac_gibbs_excess(&groups,&interaction,t,&x,&mut work).unwrap()]);
        check::<T>(16, &[groups_wire.as_slice(), table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &{ let mut expected = vec![T::from_f64(0.0);2]; unifac_dortmund::unifac_dortmund_ln_gamma(&groups,&interaction,t,&x,&mut work,&mut expected).unwrap(); expected });
        check::<T>(17, &[groups_wire.as_slice(), table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &[unifac_dortmund::unifac_dortmund_gibbs_excess(&groups,&interaction,t,&x,&mut work).unwrap()]);
        check::<f64>(18, &[2.0, 2.0], &[8.0]);
        check::<T>(19, &[0.7, 1.3, 0.3], &binary::margules_ln_gamma_dx(a,b,z).unwrap());
        check::<T>(20, &[0.7, 1.3, 0.3], &[binary::margules_stability(a,b,z).unwrap()]);
        check::<T>(21, &[0.7, 1.3, 0.3], &binary::van_laar_ln_gamma_dx(a,b,z).unwrap());
        check::<T>(22, &[0.7, 1.3, 0.3], &[binary::van_laar_stability(a,b,z).unwrap()]);
        check::<T>(23, &[table_wire.as_slice(), &[4.0, 0.0, 0.3, 0.3, 0.0, 310.1, 0.3, 0.7]].concat(), &{ let mut expected = vec![T::from_f64(0.0);4]; nrtl::nrtl_ln_gamma_dn(&interaction,&alpha,t,&x,&mut work,&mut expected).unwrap(); expected });
        check::<T>(24, &[2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &{ let mut expected = vec![T::from_f64(0.0);4]; regular::regular_ln_gamma_dn(&v,&delta,t,&x,&mut expected).unwrap(); expected });
        check::<T>(25, &[2.0, 0.0001, 0.0002, 2.0, 18000.0, 21000.0, 310.1, 0.3, 0.7], &{ let mut expected = vec![T::from_f64(0.0);4]; regular::regular_flory_huggins_ln_gamma_dn(&v,&delta,t,&x,&mut expected).unwrap(); expected });
        check::<T>(26, &[&[2.0, 1.1, 1.7, 2.0, 0.9, 1.3][..], table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &{ let mut expected = vec![T::from_f64(0.0);4]; uniquac::uniquac_ln_gamma_dn(&r,&q,&interaction,t,&x,&mut work,&mut expected).unwrap(); expected });
        let (alpha_dt, mut dwork) = (cv(&[0.0, 0.3 / 1024.0, 0.3 / 1024.0, 0.0]), vec![0.0; 8]);
        let mut e2 = vec![T::from_f64(0.0); 2]; let mut e4 = vec![T::from_f64(0.0); 4];
        derivatives_t::wilson_ln_gamma_dt(&interaction,t,&x,&mut dwork,&mut e2).unwrap();
        check::<T>(34, &[table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &e2);
        check::<T>(35, &[table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &[derivatives_t::wilson_excess_enthalpy(&interaction,t,&x,&mut dwork).unwrap()]);
        derivatives_t::nrtl_ln_gamma_dt(&interaction,&alpha,&alpha_dt,t,&x,&mut dwork,&mut e2).unwrap();
        let nrtl_wire = [table_wire.as_slice(), &[4.0, 0.0, 0.3, 0.3, 0.0, 4.0, 0.0, 0.3 / 1024.0, 0.3 / 1024.0, 0.0, 310.1, 0.3, 0.7]].concat();
        check::<T>(36, &nrtl_wire, &e2);
        check::<T>(37, &nrtl_wire, &[derivatives_t::nrtl_excess_enthalpy(&interaction,&alpha,&alpha_dt,t,&x,&mut dwork).unwrap()]);
        let uni_wire = [&[2.0, 1.1, 1.7, 2.0, 0.9, 1.3][..], table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat();
        derivatives_t::uniquac_ln_gamma_dt(&r,&q,&interaction,t,&x,&mut dwork,&mut e2).unwrap();
        check::<T>(38, &uni_wire, &e2);
        check::<T>(39, &uni_wire, &[derivatives_t::uniquac_excess_enthalpy(&r,&q,&interaction,t,&x,&mut dwork).unwrap()]);
        derivatives_n::wilson_ln_gamma_dn(&interaction,t,&x,&mut dwork[..2],&mut e4).unwrap();
        check::<T>(40, &[table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat(), &e4);
        let g_wire = [groups_wire.as_slice(), table_wire.as_slice(), &[310.1, 0.3, 0.7]].concat();
        let mut gwork = vec![0.0; 14]; let mut g4 = vec![T::from_f64(0.0); 4];
        unifac_derivatives::unifac_ln_gamma_dt(&groups,&interaction,t,&x,&mut gwork,&mut e2).unwrap();
        check::<T>(41, &g_wire, &e2);
        check::<T>(42, &g_wire, &[unifac_derivatives::unifac_excess_enthalpy(&groups,&interaction,t,&x,&mut gwork).unwrap()]);
        unifac_derivatives::unifac_ln_gamma_dn(&groups,&interaction,t,&x,&mut gwork,&mut g4).unwrap();
        check::<T>(43, &g_wire, &g4);
        unifac_derivatives::unifac_dortmund_ln_gamma_dt(&groups,&interaction,t,&x,&mut gwork,&mut e2).unwrap();
        check::<T>(44, &g_wire, &e2);
        check::<T>(45, &g_wire, &[unifac_derivatives::unifac_dortmund_excess_enthalpy(&groups,&interaction,t,&x,&mut gwork).unwrap()]);
        unifac_derivatives::unifac_dortmund_ln_gamma_dn(&groups,&interaction,t,&x,&mut gwork,&mut g4).unwrap();
        check::<T>(46, &g_wire, &g4);
        let mut bad_wire = g_wire.clone(); if let Some(last) = bad_wire.len().checked_sub(3) { bad_wire[last] = 0.0; }
        let mut sink = Vec::new();
        for f in 41..=46 { assert!(matches!(call::<T>(f, &bad_wire, &mut sink), Err(Fault::Core(_)))); }
        check::<T>(27, &[2.0, 10.1, 20.3, 2.0, 0.3, 0.7, 7.0], &{ let mut expected = vec![T::from_f64(0.0);2]; let pressure = vle::bubble_pressure(&psat,&x,|_, lg| { lg.fill(T::from_f64(0.0)); Ok(()) },&mut expected).unwrap(); expected.insert(0,pressure); expected });
        check::<T>(28, &[2.0, 10.1, 20.3, 2.0, 0.3, 0.7, 7.0], &{ let mut expected = vec![T::from_f64(0.0);2]; let pressure = vle::dew_pressure(&psat,&x,|_, lg| { lg.fill(T::from_f64(0.0)); Ok(()) },&mut [T::from_f64(0.0);2],&mut expected).unwrap(); expected.insert(0,pressure); expected });
    }
    #[test]
    fn integer_slots_and_count_edges() {
        assert_eq!(integer_result(8).unwrap().to_bits(),8.0_f64.to_bits());
        let wide_value=(1_u64<<53)+1;
        if let Ok(n)=usize::try_from(wide_value) { assert_eq!(integer_result(n).unwrap().to_bits(),wide_value); assert_eq!(wide(f64::from_bits(wide_value)).unwrap(),n); }
        assert!(wide(f64::from_bits(1)).is_err());
        let mut out=vec![1.0];
        for args in [&[1.0,0.0,0.0,0.0,0.0,300.0][..], &[1.0,0.0,0.0,0.0,0.0,300.0,1.0,1.0][..]] { assert!(matches!(call::<f64>(4,args,&mut out),Err(Fault::BadCall(_)))); assert_eq!(out.len(),0); }
    }
    #[test]
    fn all_core_bits() {
        bits::<f64>();
        bits::<f32>();
    }
    #[test]
    fn error_codes_and_details() {
        for f32 in [false,true] {
            for (function,args,code,field) in [
                (0, vec![0.7,1.3,-1.0],769,"x1"),
                (4, vec![1.0,0.0,0.0,0.0,0.0,0.0,1.0],513,"t"),
                (6, vec![1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,1.0],513,"t"),
                (8, vec![1.0,1.1,1.0,0.9,1.0,0.0,0.0,0.0,0.0,0.0,1.0],513,"t"),
                (10,vec![1.0,-0.1,1.0,18000.0,310.0,1.0],257,"v"),
                (14,vec![1.0,1.0,1.0,1.1,1.0,0.9,1.0,0.0,1.0,1.0,1.0,0.0,0.0,0.0,0.0,0.0,1.0],513,"t"),
                (16,vec![1.0,1.0,1.0,1.1,1.0,0.9,1.0,0.0,1.0,1.0,1.0,0.0,0.0,0.0,0.0,0.0,1.0],513,"t"),
                (27,vec![1.0,-1.0,1.0,1.0,7.0],257,"psat"),
            ] {
                STATE.with(|s| { let mut s=s.borrow_mut(); s.args=args; s.out=vec![123.0]; });
                assert_eq!(if f32 { run::<f32>(function) } else { run::<f64>(function) },code);
                STATE.with(|s| { let s=s.borrow(); assert_eq!(s.detail.code,code); assert_eq!(s.out.len(),0); let text:Vec<_>=s.detail.field.iter().take_while(|v| **v!=0).map(|v| v.to_ne_bytes()[0]).collect(); assert_eq!(text,field.as_bytes()); });
            }
        }
        STATE.with(|s| s.borrow_mut().args=vec![0.7,1.3,0.3]);
        assert_eq!(run::<f64>(0),0);
        STATE.with(|s| assert_eq!(s.borrow().detail,ZERO));
        rm_activity_wasm_args(u32::MAX);
        STATE.with(|s| { assert_eq!(s.borrow().detail.code,100); assert_eq!(s.borrow().out.len(),0); });
        let mut out=vec![1.0];
        assert!(matches!(call::<f64>(0,&vec![0.0;MAX+1],&mut out),Err(Fault::BadCall(_))));
        assert_eq!(out.len(),0);
    }
}

/// Integer and ratio wire exports.
pub mod number_forms;
