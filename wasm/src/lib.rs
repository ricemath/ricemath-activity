//! Numbered WebAssembly calls; see docs/wasm.md for the wire format.
use core::ffi::CStr;
use std::cell::RefCell;
use ricemath_activity::{Error, Float, Groups, Interaction, binary, nrtl, regular, unifac, unifac_dortmund, uniquac, vle, wilson};
use ricemath_activity_capi::{self as capi, RmActivityErrorDetail};
/// Malformed wire call.
pub const RM_ACTIVITY_WASM_BAD_CALL: i32 = 100;
const MAX: usize = 16_777_216;
/// Stable function numbers, preserving the current C export order first.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 29] = [
    c"margules_ln_gamma",
    c"margules_gibbs_excess",
    c"van_laar_ln_gamma",
    c"van_laar_gibbs_excess",
    c"wilson_ln_gamma",
    c"wilson_gibbs_excess",
    c"nrtl_ln_gamma",
    c"nrtl_gibbs_excess",
    c"uniquac_ln_gamma",
    c"uniquac_gibbs_excess",
    c"regular_ln_gamma",
    c"regular_gibbs_excess",
    c"regular_flory_huggins_ln_gamma",
    c"regular_flory_huggins_gibbs_excess",
    c"unifac_ln_gamma",
    c"unifac_gibbs_excess",
    c"unifac_dortmund_ln_gamma",
    c"unifac_dortmund_gibbs_excess",
    c"unifac_work_len",
    c"margules_ln_gamma_dx",
    c"margules_stability",
    c"van_laar_ln_gamma_dx",
    c"van_laar_stability",
    c"nrtl_ln_gamma_dn",
    c"regular_ln_gamma_dn",
    c"regular_flory_huggins_ln_gamma_dn",
    c"uniquac_ln_gamma_dn",
    c"bubble_pressure",
    c"dew_pressure",
];
/// Wire error or unchanged core error.
#[derive(Debug)]
pub enum Fault {
    /// Invalid count, number or encoding.
    BadCall(&'static str),
    /// Model validation or computation error.
    Core(Error),
}
impl From<Error> for Fault { fn from(e: Error) -> Self { Self::Core(e) } }
fn bad() -> Fault { Fault::BadCall("invalid argument list") }
struct Reader<'a>(&'a [f64]);
impl Reader<'_> {
    fn scalar<T: Float>(&mut self) -> Result<T, Fault> {
        let (v, rest) = self.0.split_first().ok_or_else(bad)?;
        self.0 = rest; Ok(T::from_f64(*v))
    }
    fn integer(&mut self) -> Result<usize, Fault> {
        let value = self.scalar::<f64>()?;
        let n = value.to_string().parse::<usize>().map_err(|_| bad())?;
        if n > MAX { return Err(bad()); } Ok(n)
    }
    fn slice<T: Float>(&mut self) -> Result<Vec<T>, Fault> {
        let n = self.integer()?;
        let (v, rest) = self.0.split_at_checked(n).ok_or_else(bad)?;
        self.0 = rest; Ok(convert(v))
    }
    fn tail<T: Float>(&mut self) -> Vec<T> { let v = convert(self.0); self.0 = &[]; v }
}
fn convert<T: Float>(v: &[f64]) -> Vec<T> { v.iter().copied().map(T::from_f64).collect() }
fn bounded(n: usize, m: usize) -> Result<usize, Fault> { n.checked_mul(m).filter(|v| *v <= MAX).ok_or_else(bad) }
macro_rules! table {
    ($reader:ident, $table:ident) => {
        let n = $reader.integer()?;
        let [a,b,e,f] = [$reader.slice::<T>()?, $reader.slice()?, $reader.slice()?, $reader.slice()?];
        let $table = Interaction::new(n,&a,&b,&e,&f)?;
    };
}
macro_rules! result {
    ($out:ident, $value:expr) => { $out.extend($value.into_iter().map(Float::to_f64)) };
}
/// Call a numbered function with owned scratch space and no model equations.
/// # Errors
/// Returns `BadCall` for malformed wire data, otherwise the original core error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX { return Err(bad()); }
    let mut r = Reader(args);
    let mut values = Vec::new();
    dispatch::<T>(function, &mut r, &mut values)?;
    if !r.0.is_empty() { return Err(bad()); }
    *out = values; Ok(())
}
#[rustfmt::skip]
fn dispatch<T: Float>(function: u32, r: &mut Reader<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        0 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); result!(out, binary::margules_ln_gamma(a,b,x)?); }
        1 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); out.push(binary::margules_gibbs_excess(a,b,x)?.to_f64()); }
        2 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); result!(out, binary::van_laar_ln_gamma(a,b,x)?); }
        3 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); out.push(binary::van_laar_gibbs_excess(a,b,x)?.to_f64()); }
        4 => { table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = model.count(); let mut work = vec![0.0; n]; let mut values = vec![T::from_f64(0.0); n]; wilson::wilson_ln_gamma(&model,t,&x,&mut work,&mut values)?; result!(out, values); }
        5 => { table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = model.count(); out.push(wilson::wilson_gibbs_excess(&model,t,&x)?.to_f64()); }
        6 => { table!(r, model); let alpha = r.slice::<T>()?; let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = model.count(); let mut work = vec![0.0; bounded(n, 2)?]; let mut values = vec![T::from_f64(0.0); n]; nrtl::nrtl_ln_gamma(&model,&alpha,t,&x,&mut work,&mut values)?; result!(out, values); }
        7 => { table!(r, model); let alpha = r.slice::<T>()?; let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = model.count(); out.push(nrtl::nrtl_gibbs_excess(&model,&alpha,t,&x)?.to_f64()); }
        8 => { let (v,q) = (r.slice::<T>()?, r.slice::<T>()?); table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = model.count(); let mut work = vec![0.0; n]; let mut values = vec![T::from_f64(0.0); n]; uniquac::uniquac_ln_gamma(&v,&q,&model,t,&x,&mut work,&mut values)?; result!(out, values); }
        9 => { let (v,q) = (r.slice::<T>()?, r.slice::<T>()?); table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = model.count(); out.push(uniquac::uniquac_gibbs_excess(&v,&q,&model,t,&x)?.to_f64()); }
        10 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = v.len(); let mut values = vec![T::from_f64(0.0); n]; regular::regular_ln_gamma(&v,&d,t,&x,&mut values)?; result!(out, values); }
        11 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = v.len(); out.push(regular::regular_gibbs_excess(&v,&d,t,&x)?.to_f64()); }
        12 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = v.len(); let mut values = vec![T::from_f64(0.0); n]; regular::regular_flory_huggins_ln_gamma(&v,&d,t,&x,&mut values)?; result!(out, values); }
        13 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = v.len(); out.push(regular::regular_flory_huggins_gibbs_excess(&v,&d,t,&x)?.to_f64()); }
        14 => { let (n,m) = (r.integer()?,r.integer()?); let (v,q) = (r.slice::<T>()?,r.slice::<T>()?); let main = r.slice::<f64>()?.iter().map(|v| Reader(&[*v]).integer()).collect::<Result<Vec<_>,_>>()?; let nu = r.slice::<T>()?; bounded(n,v.len())?; let groups = Groups::new(n,m,&v,&q,&main,&nu)?; table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = groups.components(); let mut work = vec![0.0; unifac::unifac_work_len(n,v.len())]; let mut values = vec![T::from_f64(0.0); n]; unifac::unifac_ln_gamma(&groups,&model,t,&x,&mut work,&mut values)?; result!(out, values); }
        15 => { let (n,m) = (r.integer()?,r.integer()?); let (v,q) = (r.slice::<T>()?,r.slice::<T>()?); let main = r.slice::<f64>()?.iter().map(|v| Reader(&[*v]).integer()).collect::<Result<Vec<_>,_>>()?; let nu = r.slice::<T>()?; bounded(n,v.len())?; let groups = Groups::new(n,m,&v,&q,&main,&nu)?; table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = groups.components(); let mut work = vec![0.0; unifac::unifac_work_len(n,v.len())]; out.push(unifac::unifac_gibbs_excess(&groups,&model,t,&x,&mut work)?.to_f64()); }
        16 => { let (n,m) = (r.integer()?,r.integer()?); let (v,q) = (r.slice::<T>()?,r.slice::<T>()?); let main = r.slice::<f64>()?.iter().map(|v| Reader(&[*v]).integer()).collect::<Result<Vec<_>,_>>()?; let nu = r.slice::<T>()?; bounded(n,v.len())?; let groups = Groups::new(n,m,&v,&q,&main,&nu)?; table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = groups.components(); let mut work = vec![0.0; unifac::unifac_work_len(n,v.len())]; let mut values = vec![T::from_f64(0.0); n]; unifac_dortmund::unifac_dortmund_ln_gamma(&groups,&model,t,&x,&mut work,&mut values)?; result!(out, values); }
        17 => { let (n,m) = (r.integer()?,r.integer()?); let (v,q) = (r.slice::<T>()?,r.slice::<T>()?); let main = r.slice::<f64>()?.iter().map(|v| Reader(&[*v]).integer()).collect::<Result<Vec<_>,_>>()?; let nu = r.slice::<T>()?; bounded(n,v.len())?; let groups = Groups::new(n,m,&v,&q,&main,&nu)?; table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = groups.components(); let mut work = vec![0.0; unifac::unifac_work_len(n,v.len())]; out.push(unifac_dortmund::unifac_dortmund_gibbs_excess(&groups,&model,t,&x,&mut work)?.to_f64()); }
        18 => { let (n,g) = (r.integer()?, r.integer()?); out.push(f64::from_bits(u64::try_from(unifac::unifac_work_len(n,g)).map_err(|_| bad())?)); }
        19 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); result!(out, binary::margules_ln_gamma_dx(a,b,x)?); }
        20 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); out.push(binary::margules_stability(a,b,x)?.to_f64()); }
        21 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); result!(out, binary::van_laar_ln_gamma_dx(a,b,x)?); }
        22 => { let (a,b,x) = (r.scalar::<T>()?, r.scalar()?, r.scalar()?); out.push(binary::van_laar_stability(a,b,x)?.to_f64()); }
        23 => { table!(r, model); let alpha = r.slice::<T>()?; let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = model.count(); let mut work = vec![0.0; bounded(n, 2)?]; let mut values = vec![T::from_f64(0.0); bounded(n,n)?]; nrtl::nrtl_ln_gamma_dn(&model,&alpha,t,&x,&mut work,&mut values)?; result!(out, values); }
        24 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = v.len(); let mut values = vec![T::from_f64(0.0); bounded(n,n)?]; regular::regular_ln_gamma_dn(&v,&d,t,&x,&mut values)?; result!(out, values); }
        25 => { let (v,d) = (r.slice::<T>()?, r.slice::<T>()?); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = v.len(); let mut values = vec![T::from_f64(0.0); bounded(n,n)?]; regular::regular_flory_huggins_ln_gamma_dn(&v,&d,t,&x,&mut values)?; result!(out, values); }
        26 => { let (v,q) = (r.slice::<T>()?, r.slice::<T>()?); table!(r, model); let t = r.scalar::<T>()?; let x = r.tail::<T>(); let n = model.count(); let mut work = vec![0.0; n]; let mut values = vec![T::from_f64(0.0); bounded(n,n)?]; uniquac::uniquac_ln_gamma_dn(&v,&q,&model,t,&x,&mut work,&mut values)?; result!(out, values); }
        27 => { let psat = r.slice::<T>()?; let slot = u32::try_from(r.integer()?).map_err(|_| bad())?; let x = r.tail::<T>(); let n = psat.len(); let mut values = vec![T::from_f64(0.0); n]; out.push(vle::bubble_pressure(&psat,&x,|x,lg| callback(slot,x,lg),&mut values)?.to_f64()); result!(out, values); }
        28 => { let psat = r.slice::<T>()?; let slot = u32::try_from(r.integer()?).map_err(|_| bad())?; let x = r.tail::<T>(); let n = psat.len(); let mut values = vec![T::from_f64(0.0); n]; let mut work = vec![T::from_f64(0.0);n]; out.push(vle::dew_pressure(&psat,&x,|x,lg| callback(slot,x,lg),&mut work,&mut values)?.to_f64()); result!(out, values); }
        _ => return Err(bad()),
    }
    Ok(())
}
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" { fn rm_activity_host_call(slot: u32, x: f64) -> f64; }
fn callback<T: Float>(slot: u32, x: &[T], lg: &mut [T]) -> Result<(), Error> {
    let mut frame = vec![0.0; 1 + x.len() + lg.len()];
    if let Some(n) = frame.first_mut() { *n = f64::from(u32::try_from(x.len()).unwrap_or(0)); }
    for (v, x) in frame.iter_mut().skip(1).zip(x) { *v = x.to_f64(); }
    #[cfg(target_arch = "wasm32")]
    // SAFETY: the host reads the frame and writes its output half during this call only.
    let status = unsafe { rm_activity_host_call(slot, f64::from(address(frame.as_ptr()))) };
    #[cfg(not(target_arch = "wasm32"))]
    let status = { let _ = slot; 0.0 };
    if status != 0.0 { return Err(Error::NoValue { reason: "host callback failed" }); }
    for (v, value) in lg.iter_mut().zip(frame.iter().skip(1 + x.len())) { *v = T::from_f64(*value); }
    Ok(())
}
const ZERO: RmActivityErrorDetail = RmActivityErrorDetail { code:0,set:0,expected:0,found:0,index:0,expected_value:0.0,found_value:0.0,field:[0;32],reason:[0;128] };
struct State { args: Vec<f64>, out: Vec<f64>, detail: RmActivityErrorDetail }
std::thread_local! { static STATE: RefCell<State> = const { RefCell::new(State { args:Vec::new(), out:Vec::new(), detail:ZERO }) }; }
fn parameters(function: u32) -> &'static [&'static [&'static str]] {
    match function {
        0..=3 | 19..=22 => &[&["a12"], &["a21"], &["x1"], &["out"]],
        4..=9 | 14..=17 | 23 | 26 => &[&["lambda","model","n","m","a","b","e","f","alpha","r","q","main","nu","psi"], &["t"], &["x"], &["x_len"], &["work"], &["work_len"], &["out"]],
        10..=13 | 24..=25 => &[&["model","v","delta"], &["t"], &["x"], &["x_len"], &["out"]],
        _ => &[&["psat"], &["x","y"], &["ln_gamma"], &["work"], &["out"]],
    }
}
fn run<T: Float>(function: u32) -> i32 {
    let args = STATE.with(|s| core::mem::take(&mut s.borrow_mut().args));
    let mut out = Vec::new();
    let detail = match call::<T>(function, &args, &mut out) {
        Ok(()) => ZERO,
        Err(Fault::Core(e)) => capi::fault_of(&e,parameters(function)).detail(),
        Err(Fault::BadCall(_)) => RmActivityErrorDetail { code:RM_ACTIVITY_WASM_BAD_CALL, ..ZERO },
    };
    let code = detail.code;
    STATE.with(|s| *s.borrow_mut() = State { args,out,detail }); code
}
fn address<T>(ptr: *const T) -> u32 { u32::try_from(ptr as usize).unwrap_or(0) }
macro_rules! export {
    ($name:ident($($arg:ident: $kind:ty),*) -> $ret:ty, $body:expr) => {
        /// WebAssembly ABI export; see docs/wasm.md for lifetime and call rules.
        // SAFETY: unique symbol with the documented C ABI.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg:$kind),*) -> $ret { $body }
    };
}
export!(rm_activity_wasm_args(count:u32) -> u32, STATE.with(|s| {
    let mut s = s.borrow_mut(); s.out.clear(); s.detail = ZERO;
    let count = usize::try_from(count).unwrap_or(usize::MAX);
    s.args.clear();
    if count > MAX { s.detail.code = RM_ACTIVITY_WASM_BAD_CALL; return 0; }
    s.args.resize(count,0.0); address(s.args.as_ptr())
}));
export!(rm_activity_wasm_call(function:u32) -> i32, run::<f64>(function));
export!(rm_activity_wasm_call_f32(function:u32) -> i32, run::<f32>(function));
export!(rm_activity_wasm_result_ptr() -> u32, STATE.with(|s| address(s.borrow().out.as_ptr())));
export!(rm_activity_wasm_result_len() -> u32, STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0)));
export!(rm_activity_wasm_error_ptr() -> u32, STATE.with(|s| address(core::ptr::from_ref(&s.borrow().detail))));
export!(rm_activity_wasm_function_count() -> u32, 29);
export!(rm_activity_wasm_function_name(function:u32) -> u32, FUNCTION_NAMES.get(usize::try_from(function).unwrap_or(usize::MAX)).map_or(0,|s| address(s.as_ptr())));
export!(rm_activity_wasm_status_name(status:i32) -> u32, if status == RM_ACTIVITY_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(capi::rm_activity_error_kind_name(capi::rm_activity_error_kind(status))) });
export!(rm_activity_wasm_version() -> u32, address(capi::rm_activity_version()));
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
    #[rustfmt::skip]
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
        let expected = vec![f64::from_bits(8)];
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
