//! Tests for error-kind helpers and the null-pointer checks of the UNIQUAC and Regular tables.
#![cfg(test)]
use core::{ffi::CStr, ptr};
use ricemath_activity::{self as core_api, Error, Interaction};
use ricemath_activity_capi::*;

fn name_of(kind: i32) -> String {
    let p = rm_activity_error_kind_name(kind);
    // SAFETY: the function returns a static nul-terminated string.
    unsafe { CStr::from_ptr(p) }
        .to_str()
        .map(str::to_owned)
        .unwrap_or_default()
}
fn text(buf: &[core::ffi::c_char]) -> Vec<u8> {
    buf.iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect()
}

#[test]
fn kind_masks_low_byte() {
    for (code, kind) in [
        (0, 0),
        (1, 1),
        (258, 2),
        (262, 6),
        (260, 4),
        (0x205, 5),
        (0x1_0003, 3),
        (255, 255),
        (256, 0),
        (-1, 255),
    ] {
        assert_eq!(rm_activity_error_kind(code), kind, "code {code}");
    }
}

#[test]
fn kind_names_are_exact() {
    let names = [
        "ok",
        "invalid_input",
        "no_value",
        "not_converged",
        "null_pointer",
        "panic",
        "unknown_error",
    ];
    for (kind, want) in names.iter().enumerate() {
        assert_eq!(name_of(i32::try_from(kind).unwrap_or(-1)), *want);
    }
    for kind in [7, -1, 256, i32::MAX] {
        assert_eq!(name_of(kind), "unknown");
    }
}

#[test]
fn copied_text_truncates_with_final_nul() {
    let long: &'static str = "abcdefghijklmnopqrstuvwxyz0123456789ABCDEF";
    let fault = fault_of(
        &Error::InvalidInput {
            name: long,
            reason: "short",
        },
        &[],
    );
    let d = fault.detail();
    assert_eq!(text(&d.field), long.as_bytes()[..31]);
    assert_eq!(d.field[31], 0);
    assert_eq!(text(&d.reason), b"short");
    // Exactly 31 bytes fit whole; 32 bytes lose the last one.
    let fit: &'static str = "0123456789012345678901234567890";
    let d = fault_of(
        &Error::InvalidInput {
            name: fit,
            reason: "r",
        },
        &[],
    )
    .detail();
    assert_eq!(text(&d.field), fit.as_bytes());
    let over: &'static str = "01234567890123456789012345678901";
    let d = fault_of(
        &Error::InvalidInput {
            name: over,
            reason: "r",
        },
        &[],
    )
    .detail();
    assert_eq!(text(&d.field), &over.as_bytes()[..31]);
    assert_eq!(d.field[31], 0);
}

#[test]
fn copied_text_cuts_at_char_boundary() {
    // 20 two-byte characters: byte 31 is inside a character, so 30 bytes remain.
    let wide: &'static str = "éééééééééééééééééééé";
    let d = fault_of(
        &Error::InvalidInput {
            name: wide,
            reason: "r",
        },
        &[],
    )
    .detail();
    assert_eq!(text(&d.field), &wide.as_bytes()[..30]);
    assert_eq!(d.field[30], 0);
    assert_eq!(d.field[31], 0);
}

struct Tab {
    a: [f64; 4],
    b: [f64; 4],
    e: [f64; 4],
    f: [f64; 4],
}
fn tab() -> Tab {
    Tab {
        a: [0.0, 0.3, 0.2, 0.0],
        b: [0.0, 10.0, 20.0, 0.0],
        e: [0.0; 4],
        f: [0.0; 4],
    }
}
fn table(t: &Tab) -> RmActivityInteraction<f64> {
    RmActivityInteraction {
        n: 2,
        a: t.a.as_ptr(),
        a_len: 4,
        b: t.b.as_ptr(),
        b_len: 4,
        e: t.e.as_ptr(),
        e_len: 4,
        f: t.f.as_ptr(),
        f_len: 4,
    }
}
fn dirty_detail() -> RmActivityErrorDetail {
    RmActivityErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: u64::MAX,
        found: u64::MAX,
        index: u64::MAX,
        expected_value: -123.5,
        found_value: -123.5,
        field: [0x5a; 32],
        reason: [0x5a; 128],
    }
}
fn field(d: &RmActivityErrorDetail) -> String {
    String::from_utf8(text(&d.field)).unwrap_or_default()
}

fn uniquac(model: &RmActivityUniquac<f64>) -> RmActivityErrorDetail {
    let x = [0.4, 0.6];
    let mut out = -123.5_f64;
    let mut d = dirty_detail();
    // SAFETY: all non-null pointers are valid for their lengths; null ones have the length
    // zero or are reported before use.
    let rc = unsafe {
        rm_activity_uniquac_gibbs_excess(model, 300.0, x.as_ptr(), 2, &raw mut out, &raw mut d)
    };
    assert_eq!(rc, d.code);
    assert_ne!(rc, 0);
    assert_eq!(out.to_bits(), (-123.5_f64).to_bits());
    assert_eq!(d.set, 0);
    assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
    assert_eq!(d.expected_value.to_bits(), 0);
    assert_eq!(d.found_value.to_bits(), 0);
    assert_eq!(d.field[31], 0);
    assert_eq!(d.reason[127], 0);
    if rm_activity_error_kind(rc) == RM_ACTIVITY_NULL_POINTER {
        assert_eq!(text(&d.reason), b"the pointer is null");
        assert_eq!(name_of(rm_activity_error_kind(rc)), "null_pointer");
    }
    d
}

#[test]
fn uniquac_null_r_or_q_is_reported() {
    let t = tab();
    let rq = [1.0, 2.0];
    let mk = |r: *const f64, r_len, q: *const f64, q_len| RmActivityUniquac {
        tau: table(&t),
        r,
        r_len,
        q,
        q_len,
    };
    let d = uniquac(&mk(ptr::null(), 2, rq.as_ptr(), 2));
    assert_eq!((d.code, field(&d).as_str()), (260, "r"));
    assert_eq!(rm_activity_error_kind(d.code), RM_ACTIVITY_NULL_POINTER);
    let d = uniquac(&mk(rq.as_ptr(), 2, ptr::null(), 2));
    assert_eq!((d.code, field(&d).as_str()), (260, "q"));
    // r is reported first when both are null.
    let d = uniquac(&mk(ptr::null(), 1, ptr::null(), 1));
    assert_eq!((d.code, field(&d).as_str()), (260, "r"));
    // A null pointer with length zero is not a null-pointer error; the core decides.
    let d = uniquac(&mk(ptr::null(), 0, rq.as_ptr(), 2));
    let want = core_api::uniquac::uniquac_gibbs_excess(
        &[],
        &rq,
        &Interaction::new(2, &t.a, &t.b, &t.e, &t.f).expect("table"),
        300.0,
        &[0.4, 0.6],
    );
    assert_core_invalid(&d, want);
    let d = uniquac(&mk(rq.as_ptr(), 2, ptr::null(), 0));
    assert_core_invalid(
        &d,
        core_api::uniquac::uniquac_gibbs_excess(
            &rq,
            &[],
            &Interaction::new(2, &t.a, &t.b, &t.e, &t.f).expect("table"),
            300.0,
            &[0.4, 0.6],
        ),
    );
    let d = uniquac(&mk(ptr::null(), 0, ptr::null(), 1));
    assert_eq!((d.code, field(&d).as_str()), (260, "q"));
}

fn regular(model: &RmActivityRegular<f64>) -> RmActivityErrorDetail {
    let x = [0.4, 0.6];
    let mut out = -123.5_f64;
    let mut d = dirty_detail();
    // SAFETY: all non-null pointers are valid for their lengths; null ones have the length
    // zero or are reported before use.
    let rc = unsafe {
        rm_activity_regular_gibbs_excess(model, 300.0, x.as_ptr(), 2, &raw mut out, &raw mut d)
    };
    assert_eq!(rc, d.code);
    assert_ne!(rc, 0);
    assert_eq!(out.to_bits(), (-123.5_f64).to_bits());
    assert_eq!(d.set, 0);
    assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
    assert_eq!(d.expected_value.to_bits(), 0);
    assert_eq!(d.found_value.to_bits(), 0);
    assert_eq!(d.field[31], 0);
    assert_eq!(d.reason[127], 0);
    if rm_activity_error_kind(rc) == RM_ACTIVITY_NULL_POINTER {
        assert_eq!(text(&d.reason), b"the pointer is null");
        assert_eq!(name_of(rm_activity_error_kind(rc)), "null_pointer");
    }
    d
}

#[test]
fn regular_null_v_or_delta_is_reported() {
    let vd = [5.0e-5, 1.0e-4];
    let mk = |v: *const f64, v_len, delta: *const f64, delta_len| RmActivityRegular {
        v,
        v_len,
        delta,
        delta_len,
    };
    let d = regular(&mk(ptr::null(), 2, vd.as_ptr(), 2));
    assert_eq!((d.code, field(&d).as_str()), (260, "v"));
    let d = regular(&mk(vd.as_ptr(), 2, ptr::null(), 2));
    assert_eq!((d.code, field(&d).as_str()), (260, "delta"));
    let d = regular(&mk(ptr::null(), 1, ptr::null(), 1));
    assert_eq!((d.code, field(&d).as_str()), (260, "v"));
    let d = regular(&mk(ptr::null(), 0, vd.as_ptr(), 2));
    assert_core_invalid(
        &d,
        core_api::regular::regular_gibbs_excess(&[], &vd, 300.0, &[0.4, 0.6]),
    );
    let d = regular(&mk(vd.as_ptr(), 2, ptr::null(), 0));
    assert_core_invalid(
        &d,
        core_api::regular::regular_gibbs_excess(&vd, &[], 300.0, &[0.4, 0.6]),
    );
    let d = regular(&mk(ptr::null(), 0, ptr::null(), 1));
    assert_eq!((d.code, field(&d).as_str()), (260, "delta"));
}

fn assert_core_invalid(detail: &RmActivityErrorDetail, result: Result<f64, Error>) {
    let Error::InvalidInput { name, reason } = result.expect_err("empty field") else {
        panic!("expected invalid core input");
    };
    assert_eq!(detail.code, 257);
    assert_eq!(rm_activity_error_kind(detail.code), 1);
    assert_eq!(
        name_of(rm_activity_error_kind(detail.code)),
        "invalid_input"
    );
    assert_eq!(text(&detail.field), name.as_bytes());
    assert_eq!(text(&detail.reason), reason.as_bytes());
}

#[test]
fn reason_text_fits_or_truncates_at_exact_capacity() {
    // Given text at either side of the 127-byte capacity, copying keeps a final nul.
    const LONG: &str = concat!(
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    );
    for reason in [LONG.get(..127).expect("127-byte prefix"), LONG] {
        let d = fault_of(&Error::InvalidInput { name: "r", reason }, &[]).detail();
        assert_eq!(text(&d.reason), LONG.as_bytes()[..127]);
        assert_eq!(d.reason[127], 0);
    }
}
