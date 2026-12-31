//! The indexed C forms must be generated, available, and documented.
use std::process::Command;

#[test]
fn given_index_when_generated_then_all_forms_or_named_reasons_are_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let output = Command::new("python3")
        .args(["-I", "tools/gen_capi_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_activity.h")).unwrap();
    let omissions = std::fs::read_to_string(root.join("docs/c-number-form-omissions.md")).unwrap();
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        if cells[2] == "-" {
            continue;
        }
        let name = cells[1];
        let omitted = omissions.contains(&format!("| `{name}` |"));
        for (column, suffix) in [(3, "_f32"), (5, "_ratio"), (6, "_i64")] {
            if cells[column] != "-" {
                assert!(
                    header.contains(&format!("rm_activity_{name}{suffix}(")) || omitted,
                    "{name}{suffix}: no C form or named reason"
                );
            }
        }
    }
}

#[test]
fn given_exact_or_rounded_inputs_when_converted_then_preserve_values_and_error_details() {
    use ricemath_activity_capi::*;
    let r = |num, den| RmRatio { num, den };
    let mut out = r(7, 1);
    // SAFETY: out holds one aligned, exclusive ratio; the optional detail is null.
    let code = unsafe {
        rm_activity_margules_gibbs_excess_ratio(
            r(9_007_199_254_740_993, 1),
            r(9_007_199_254_740_993, 1),
            r(1, 2),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out, r(9_007_199_254_740_993, 4));
    // SAFETY: out remains exclusive writable storage for one ratio.
    let code = unsafe {
        rm_activity_margules_gibbs_excess_ratio(
            r(i64::MAX, 1),
            r(i64::MAX, 1),
            r(1, 3),
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(rm_activity_error_kind(code), RM_ACTIVITY_NO_VALUE);
    assert_eq!(out, r(9_007_199_254_740_993, 4));
    // SAFETY: zeroed C detail fields are valid integers, characters and floats.
    let mut detail: RmActivityErrorDetail = unsafe { core::mem::zeroed() };
    let mut rounded = 7.0;
    // SAFETY: both outputs are aligned, exclusive and disjoint.
    let code = unsafe {
        rm_activity_van_laar_gibbs_excess_ratio(
            r(9_007_199_254_740_993, 1),
            r(1, 1),
            r(1, 2),
            &raw mut rounded,
            &raw mut detail,
        )
    };
    assert_eq!(rm_activity_error_kind(code), RM_ACTIVITY_INVALID_INPUT);
    assert_eq!(code, detail.code);
    assert_eq!(rounded, 7.0);
    // SAFETY: a null output is checked before any value is written; detail is writable.
    let code = unsafe {
        rm_activity_van_laar_gibbs_excess_ratio(
            r(1, 1),
            r(1, 1),
            r(1, 2),
            core::ptr::null_mut(),
            &raw mut detail,
        )
    };
    assert_eq!(rm_activity_error_kind(code), RM_ACTIVITY_NULL_POINTER);
    // SAFETY: the outputs are aligned, exclusive, and disjoint.
    let code = unsafe {
        rm_activity_van_laar_gibbs_excess_ratio(
            r(-1, -1),
            r(1, 1),
            r(-1, -2),
            &raw mut rounded,
            &raw mut detail,
        )
    };
    assert_eq!(code, 0);
    assert_eq!(rounded, 0.25);
    assert_eq!(detail.code, 0);
    assert_eq!(detail.set, 0);
}

#[test]
fn given_excluded_c_forms_when_kotlin_page_checked_then_names_and_reasons_are_present() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let exclusions =
        std::fs::read_to_string(root.join("kotlin/not-in-this-package.tsv")).unwrap();
    let page = std::fs::read_to_string(root.join("kotlin/README.md")).unwrap();
    for row in exclusions.lines().filter(|line| !line.is_empty()) {
        let (name, reason) = row.split_once('\t').unwrap();
        let name = name.strip_prefix("rm_activity_").unwrap();
        assert!(page.contains(&format!("`{name}`")), "missing name: {name}");
        assert!(page.contains(reason), "missing reason for {name}: {reason}");
    }
    let output = Command::new("python3")
        .args(["-I", "tools/gen_kotlin.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_ratio_header_when_python_loads_abi_then_signed_integer_types_are_preserved() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    // Exercise the real header parser without depending on a compiled shared library.
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import ctypes
import runpy
from unittest.mock import Mock, patch

with patch('ctypes.CDLL', return_value=Mock()):
    abi = runpy.run_path('python/pyrmathactivity/_native.py')
ratio = abi['TYPES']['rm_ratio']
assert ratio._fields_ == [('num', ctypes.c_int64), ('den', ctypes.c_int64)]
value = ratio(2**53 + 1, -7)
assert (value.num, value.den) == (2**53 + 1, -7)
prototypes = {name: args for name, args, _ in abi['PROTOTYPES']}
assert prototypes['rm_activity_margules_gibbs_excess_ratio'][:3] == [ratio] * 3
assert prototypes['rm_activity_margules_gibbs_excess_i64'][:3] == [ctypes.c_int64] * 3
try:
    abi['declaration']('unknown_number value')
except KeyError:
    pass
else:
    raise AssertionError('unknown C types must still fail')
",
        ])
        .env("RICEMATH_ACTIVITY_LIB", "unused-for-header-parser-test")
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}
