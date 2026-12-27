pub const PANEL: usize = 16;
pub const ROWS: usize = if cfg!(target_arch = "wasm32") { 4 } else { 6 };

/// out[i][0..PANEL] = sum over k of x[i][k] * p[k][0..PANEL], for M rows.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
#[inline(always)]
pub fn dot_plain<const M: usize>(x: &[f32], p: &[f32], out: &mut [[f32; PANEL]; ROWS]) {
    let n = p.len() / PANEL;
    let mut acc = [[0.0f32; PANEL]; M];
    for (k, w) in p.chunks_exact(PANEL).enumerate() {
        for (i, a) in acc.iter_mut().enumerate() {
            let v = x[i * n + k];
            a.iter_mut().zip(w).for_each(|(a, w)| *a += v * w);
        }
    }
    out[..M].copy_from_slice(&acc);
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn dot_avx2<const M: usize>(x: &[f32], p: &[f32], out: &mut [[f32; PANEL]; ROWS]) {
    use std::arch::x86_64::*;
    let n = p.len() / PANEL;
    assert!(x.len() >= M * n && M <= ROWS);
    let (x, p) = (x.as_ptr(), p.as_ptr());
    let mut acc = [[_mm256_setzero_ps(); 2]; M];
    for k in 0..n {
        let (a, b) = (_mm256_loadu_ps(p.add(k * PANEL)), _mm256_loadu_ps(p.add(k * PANEL + 8)));
        for (i, s) in acc.iter_mut().enumerate() {
            let v = _mm256_broadcast_ss(&*x.add(i * n + k));
            s[0] = _mm256_fmadd_ps(v, a, s[0]);
            s[1] = _mm256_fmadd_ps(v, b, s[1]);
        }
    }
    for (s, o) in acc.iter().zip(out.iter_mut()) {
        _mm256_storeu_ps(o.as_mut_ptr(), s[0]);
        _mm256_storeu_ps(o.as_mut_ptr().add(8), s[1]);
    }
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[inline(always)]
fn add_product(sum: std::arch::wasm32::v128, x: std::arch::wasm32::v128, y: std::arch::wasm32::v128) -> std::arch::wasm32::v128 {
    use std::arch::wasm32::*;
    #[cfg(target_feature = "relaxed-simd")]
    return f32x4_relaxed_madd(x, y, sum);
    #[cfg(not(target_feature = "relaxed-simd"))]
    f32x4_add(sum, f32x4_mul(x, y))
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
fn dot_wasm<const M: usize>(x: &[f32], p: &[f32], out: &mut [[f32; PANEL]; ROWS]) {
    use std::arch::wasm32::*;
    const HALF: usize = PANEL / 2;
    let n = p.len() / PANEL;
    assert!(x.len() >= M * n && M <= ROWS);
    for half in [0, HALF] {
        let mut acc = [[f32x4_splat(0.0); 2]; M];
        for k in 0..n {
            // SAFETY: k < n, and the lengths were just checked
            unsafe {
                let w = p.as_ptr().add(k * PANEL + half);
                let (a, b) = (v128_load(w.cast()), v128_load(w.add(4).cast()));
                for (i, s) in acc.iter_mut().enumerate() {
                    let v = v128_load32_splat(x.as_ptr().add(i * n + k).cast());
                    s[0] = add_product(s[0], v, a);
                    s[1] = add_product(s[1], v, b);
                }
            }
        }
        for (s, o) in acc.iter().zip(out.iter_mut()) {
            // SAFETY: half + 8 <= PANEL
            unsafe {
                v128_store(o.as_mut_ptr().add(half).cast(), s[0]);
                v128_store(o.as_mut_ptr().add(half + 4).cast(), s[1]);
            }
        }
    }
}

pub fn dot(rows: usize, x: &[f32], p: &[f32], out: &mut [[f32; PANEL]; ROWS]) {
    macro_rules! pick {
        ($f:ident) => {
            match rows { 1 => $f::<1>(x, p, out), 2 => $f::<2>(x, p, out), 3 => $f::<3>(x, p, out), 4 => $f::<4>(x, p, out), 5 => $f::<5>(x, p, out), _ => $f::<6>(x, p, out) }
        };
    }
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
        // SAFETY: the features were just detected, lengths are checked inside
        return unsafe { pick!(dot_avx2) };
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    pick!(dot_wasm);
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    pick!(dot_plain)
}
