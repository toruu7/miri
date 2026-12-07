//! High-resolution QueryPerformanceCounter helpers.

#[allow(unused_imports)]
use super::*;

pub(crate) fn qpc_now() -> i64 {
    let mut v = 0i64;
    unsafe {
        let _ = QueryPerformanceCounter(&mut v);
    }
    v
}

pub(crate) fn qpc_freq() -> f64 {
    let mut v = 1i64;
    unsafe {
        let _ = QueryPerformanceFrequency(&mut v);
    }
    v.max(1) as f64
}
