//! Says whether this processor has an x86-64 level. Exit 0: yes. Exit 3: no. Exit 2: bad use.
#[cfg(target_arch = "x86_64")]
fn has_v3() -> bool {
    is_x86_feature_detected!("avx")
        && is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("bmi1")
        && is_x86_feature_detected!("bmi2")
        && is_x86_feature_detected!("f16c")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("lzcnt")
        && is_x86_feature_detected!("movbe")
}

#[cfg(target_arch = "x86_64")]
fn has_v4() -> bool {
    has_v3()
        && is_x86_feature_detected!("avx512f")
        && is_x86_feature_detected!("avx512bw")
        && is_x86_feature_detected!("avx512cd")
        && is_x86_feature_detected!("avx512dq")
        && is_x86_feature_detected!("avx512vl")
}

#[cfg(target_arch = "x86_64")]
fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    let ok = match level.as_str() {
        "x86-64-v3" => has_v3(),
        "x86-64-v4" => has_v4(),
        _ => std::process::exit(2),
    };
    std::process::exit(if ok { 0 } else { 3 });
}

#[cfg(not(target_arch = "x86_64"))]
fn main() {
    std::process::exit(3);
}
