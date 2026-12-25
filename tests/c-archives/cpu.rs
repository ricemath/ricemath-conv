//! Tells whether this processor has an x86-64 level: `cpu <level>`.
//! Exit 0: the processor has the level. 2: it has v3 but not v4. 3: it has not v3. 1: bad use.

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v3() -> bool {
    std::arch::is_x86_feature_detected!("avx")
        && std::arch::is_x86_feature_detected!("avx2")
        && std::arch::is_x86_feature_detected!("bmi1")
        && std::arch::is_x86_feature_detected!("bmi2")
        && std::arch::is_x86_feature_detected!("f16c")
        && std::arch::is_x86_feature_detected!("fma")
        && std::arch::is_x86_feature_detected!("lzcnt")
        && std::arch::is_x86_feature_detected!("movbe")
}

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
fn has_v4() -> bool {
    has_v3()
        && std::arch::is_x86_feature_detected!("avx512f")
        && std::arch::is_x86_feature_detected!("avx512bw")
        && std::arch::is_x86_feature_detected!("avx512cd")
        && std::arch::is_x86_feature_detected!("avx512dq")
        && std::arch::is_x86_feature_detected!("avx512vl")
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v3() -> bool {
    false
}

#[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
fn has_v4() -> bool {
    false
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    let code = match level.as_str() {
        "x86-64-v3" => {
            if has_v3() {
                0
            } else {
                3
            }
        }
        "x86-64-v4" => {
            if has_v4() {
                0
            } else if has_v3() {
                2
            } else {
                3
            }
        }
        _ => 1,
    };
    println!("{level}: exit {code}");
    std::process::exit(code);
}
