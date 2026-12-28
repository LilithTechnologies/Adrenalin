#[inline(always)]
pub fn exp(x: f32) -> f32 {
    const MAGIC: f32 = 12582912.0; // 1.5 * 2^23
    let x = if x > -87.0 { x } else { -87.0 };
    let x = if x < 88.0 { x } else { 88.0 };
    let m = x * std::f32::consts::LOG2_E + MAGIC;
    let n = m - MAGIC;
    let r = x - n * 0.693_359_4 + n * 2.121_944_4e-4;
    let p = 1.0 + r * (1.0 + r * (0.5 + r * (0.166_666_55 + r * (0.041_665_8 + r * (0.008_363_1 + r * 0.001_393_7)))));
    p * f32::from_bits(m.to_bits().wrapping_sub(MAGIC.to_bits()).wrapping_add(127) << 23)
}

#[inline(always)]
fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + exp(-x))
}

macro_rules! simd {
    ($(#[$m:meta])* fn $name:ident($($a:ident: $t:ty),*) $body:block) => {
        $(#[$m])*
        pub fn $name($($a: $t),*) {
            #[inline(always)]
            fn plain($($a: $t),*) $body
            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx2,fma")]
                unsafe fn wide($($a: $t),*) { plain($($a),*) }
                if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
                    // SAFETY: the features were just detected
                    return unsafe { wide($($a),*) };
                }
            }
            plain($($a),*)
        }
    };
}

simd! {
    fn silu_all(x: &mut [f32]) {
        x.iter_mut().for_each(|v| *v *= sigmoid(*v));
    }
}

simd! {
    /// x *= silu(g)
    fn gate(x: &mut [f32], g: &[f32]) {
        x.iter_mut().zip(g).for_each(|(x, g)| *x *= g * sigmoid(*g));
    }
}

simd! {
    /// s = a s + (1 - a) v, with a = sigmoid(logit)
    fn step(s: &mut [f32], v: &[f32], logit: &[f32], out: &mut [f32]) {
        for (((s, v), a), o) in s.iter_mut().zip(v).zip(logit).zip(out) {
            let a = sigmoid(*a);
            *s = a * *s + (1.0 - a) * v;
            *o = *s;
        }
    }
}

simd! {
    fn pool(sum: &mut [f32], den: &mut [f32], max: &mut [f32], x: &[f32], g: &[f32]) {
        for ((((s, d), m), x), g) in sum.iter_mut().zip(den).zip(max).zip(x).zip(g) {
            let g = sigmoid(*g);
            *s += g * x;
            *d += g;
            *m = if *x > *m { *x } else { *m };
        }
    }
}
