pub const PANEL: usize = 16;
pub const ROWS: usize = 6;

/// out[i][0..PANEL] = sum over k of x[i][k] * p[k][0..PANEL], for M rows.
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
    pick!(dot_plain)
}
