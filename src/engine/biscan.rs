use super::linear::{Linear, BLOCK};
use super::mat::Mat;
use super::math::{gate, step};
use super::norm::RmsNorm;

pub struct BiScan {
    pub n1: RmsNorm,
    pub n2: RmsNorm,
    pub inp: Linear,
    pub out: Linear,
    pub up: Linear,
    pub down: Linear,
}

impl BiScan {
    pub fn run(&self, x: &mut Mat) {
        let (t, d) = (x.r, x.c);
        let k = d / 2;
        let mut n = vec![0.0f32; BLOCK * d];
        let mut z = vec![0.0f32; BLOCK * 3 * d];
        let mut wide = vec![0.0f32; BLOCK * 4 * d];
        let mut m = vec![0.0f32; BLOCK * 2 * d];
        let mut out = vec![0.0f32; BLOCK * d];
        let mut h = Mat::new(t, d);

        let mut proj = Mat::new(t, 3 * d);
        let mut s = vec![0.0f32; d - k];
        for lo in (0..t).step_by(BLOCK).rev() {
            let hi = (lo + BLOCK).min(t);
            let r = hi - lo;
            self.n1.apply(&x.v[lo * d..hi * d], &mut n[..r * d]);
            self.inp.apply(&n[..r * d], &mut z[..r * 3 * d]);
            for i in (0..r).rev() {
                let zi = &z[i * 3 * d..(i + 1) * 3 * d];
                step(&mut s, &zi[k..d], &zi[d + k..2 * d], &mut h.row_mut(lo + i)[k..]);
            }
            proj.v[lo * 3 * d..hi * 3 * d].copy_from_slice(&z[..r * 3 * d]);
        }
        let mut s = vec![0.0f32; k];
        for lo in (0..t).step_by(BLOCK) {
            let hi = (lo + BLOCK).min(t);
            let r = hi - lo;
            for i in lo..hi {
                let zi = &proj.v[i * 3 * d..(i + 1) * 3 * d];
                let hi = h.row_mut(i);
                step(&mut s, &zi[..k], &zi[d..d + k], &mut hi[..k]);
                gate(hi, &zi[2 * d..]);
            }
            let xb = &mut x.v[lo * d..hi * d];
            self.out.apply(&h.v[lo * d..hi * d], &mut out[..r * d]);
            xb.iter_mut().zip(&out).for_each(|(x, o)| *x += o);
            self.n2.apply(xb, &mut n[..r * d]);
            self.up.apply(&n[..r * d], &mut wide[..r * 4 * d]);
            for i in 0..r {
                let (a, g) = wide[i * 4 * d..(i + 1) * 4 * d].split_at(2 * d);
                let mi = &mut m[i * 2 * d..(i + 1) * 2 * d];
                mi.copy_from_slice(a);
                gate(mi, g);
            }
            self.down.apply(&m[..r * 2 * d], &mut out[..r * d]);
            xb.iter_mut().zip(&out).for_each(|(x, o)| *x += o);
        }
    }
}
