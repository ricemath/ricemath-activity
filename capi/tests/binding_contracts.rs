//! C binding contracts: version equals the core version, reachable error codes carry the core
//! name and reason, a later success clears the detail, and threads keep their own details.
#![cfg(test)]
use core::ffi::{CStr, c_char};
use core::ptr;
use ricemath_activity::{self as core_api, Error, binary};
use ricemath_activity_capi::*;

const BAD_X1: f64 = 2.0;

fn text(chars: &[c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c.to_ne_bytes()[0])
        .collect();
    String::from_utf8(bytes).expect("detail text is UTF-8")
}
fn dirty() -> RmActivityErrorDetail {
    RmActivityErrorDetail {
        code: 77,
        set: 0xff,
        expected: 9,
        found: 9,
        index: 9,
        expected_value: 9.0,
        found_value: 9.0,
        field: [0x5a; 32],
        reason: [0x5a; 128],
    }
}
fn margules(x1: f64, detail: &mut RmActivityErrorDetail) -> (i32, [f64; 2]) {
    let mut out = [0.0_f64; 2];
    // SAFETY: out holds two values and detail is one exclusive struct; inputs are plain values.
    let code = unsafe { rm_activity_margules_ln_gamma(0.7, 1.3, x1, out.as_mut_ptr(), detail) };
    (code, out)
}

#[test]
fn version_equals_core_and_package_version() {
    // SAFETY: version returns a static nul-terminated string.
    let v = unsafe { CStr::from_ptr(rm_activity_version()) }
        .to_str()
        .unwrap();
    assert_eq!(v, core_api::VERSION);
    assert_eq!(v, env!("CARGO_PKG_VERSION"));
}

#[test]
fn invalid_input_detail_matches_core_name_and_reason() {
    let Err(Error::InvalidInput { name, reason }) = binary::margules_ln_gamma(0.7, 1.3, BAD_X1)
    else {
        panic!("core accepted x1 = 2");
    };
    let mut d = dirty();
    let (code, _) = margules(BAD_X1, &mut d);
    assert_eq!(code, d.code);
    assert_eq!(
        rm_activity_error_kind(code),
        RM_ACTIVITY_INVALID_INPUT,
        "kind"
    );
    assert_eq!(text(&d.field), name);
    assert_eq!(text(&d.reason), reason);
}

#[test]
fn success_after_error_clears_every_detail_field() {
    let mut d = dirty();
    let (bad, _) = margules(BAD_X1, &mut d);
    assert_ne!(bad, 0);
    let (code, out) = margules(0.3, &mut d);
    assert_eq!(code, 0);
    let want: [f64; 2] = binary::margules_ln_gamma(0.7_f64, 1.3_f64, 0.3_f64).unwrap();
    assert_eq!(out[0].to_bits(), want[0].to_bits());
    assert_eq!(out[1].to_bits(), want[1].to_bits());
    assert_eq!(
        (d.code, d.set, d.expected, d.found, d.index),
        (0, 0, 0, 0, 0)
    );
    assert_eq!(d.expected_value.to_bits(), 0);
    assert_eq!(d.found_value.to_bits(), 0);
    assert!(d.field.iter().chain(d.reason.iter()).all(|&c| c == 0));
}

#[test]
fn null_output_gives_null_pointer_kind_with_field_name() {
    let mut d = dirty();
    // SAFETY: the null output is rejected before any write; detail is one exclusive struct.
    let code = unsafe { rm_activity_margules_ln_gamma(0.7, 1.3, 0.3, ptr::null_mut(), &raw mut d) };
    assert_eq!(rm_activity_error_kind(code), RM_ACTIVITY_NULL_POINTER);
    assert_eq!(text(&d.field), "out");
    assert_eq!(text(&d.reason), "the pointer is null");
}

#[test]
fn null_detail_is_accepted_and_code_is_returned() {
    let mut out = [0.0_f64; 2];
    // SAFETY: out holds two values; a null detail is allowed.
    let code = unsafe {
        rm_activity_margules_ln_gamma(0.7, 1.3, BAD_X1, out.as_mut_ptr(), ptr::null_mut())
    };
    assert_eq!(rm_activity_error_kind(code), RM_ACTIVITY_INVALID_INPUT);
}

#[test]
fn kind_names_cover_every_code_and_unknown() {
    let names = [
        "ok",
        "invalid_input",
        "no_value",
        "not_converged",
        "null_pointer",
        "panic",
        "unknown_error",
    ];
    for (kind, want) in (0_i32..).zip(names) {
        // SAFETY: the function returns a static nul-terminated string.
        let got = unsafe { CStr::from_ptr(rm_activity_error_kind_name(kind)) };
        assert_eq!(got.to_str().unwrap(), want);
    }
    // SAFETY: the function returns a static nul-terminated string.
    let got = unsafe { CStr::from_ptr(rm_activity_error_kind_name(7)) };
    assert_eq!(got.to_str().unwrap(), "unknown");
}

#[test]
fn concurrent_calls_keep_their_own_detail() {
    let handles: Vec<_> = (0..8)
        .map(|i| {
            std::thread::spawn(move || {
                for _ in 0..200 {
                    let mut d = dirty();
                    let ok = i % 2 == 0;
                    let (code, _) = margules(if ok { 0.4 } else { BAD_X1 }, &mut d);
                    if ok {
                        assert_eq!((code, d.code, d.field[0], d.reason[0]), (0, 0, 0, 0));
                    } else {
                        assert_eq!(rm_activity_error_kind(code), RM_ACTIVITY_INVALID_INPUT);
                        assert_eq!(text(&d.field), "x1");
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
}
