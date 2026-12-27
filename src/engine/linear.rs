use super::kernel::{dot, PANEL, ROWS};
use super::mat::Mat;

pub struct Linear {
    pub w: Mat,
    pub b: Option<Vec<f32>>,
}

pub const BLOCK: usize = 60;

impl Linear {
    pub fn new(w: Mat, b: Option<Vec<f32>>) -> Self {
        let mut v = vec![0.0; w.r.div_ceil(PANEL) * PANEL * w.c];
        for o in 0..w.r {
            let panel = &mut v[o / PANEL * PANEL * w.c..];
            for (k, &x) in w.row(o).iter().enumerate() {
                panel[k * PANEL + o % PANEL] = x;
            }
        }
        Linear { w: Mat { r: w.r, c: w.c, v }, b }
    }

    pub fn run(&self, x: &Mat) -> Mat {
        let mut y = Mat::new(x.r, self.w.r);
        for (x, y) in x.v.chunks(BLOCK * x.c).zip(y.v.chunks_mut(BLOCK * self.w.r)) {
            self.apply(x, y);
        }
        y
    }

    /// y = x w^T + b
    pub fn apply(&self, x: &[f32], y: &mut [f32]) {
        let (ci, co) = (self.w.c, self.w.r);
        assert!(x.len() / ci * ci == x.len() && y.len() == x.len() / ci * co);
        let mut out = [[0.0f32; PANEL]; ROWS];
        for (j, p) in self.w.v.chunks_exact(PANEL * ci).enumerate() {
            let (at, n) = (j * PANEL, PANEL.min(co - j * PANEL));
            for (x, y) in x.chunks(ROWS * ci).zip(y.chunks_mut(ROWS * co)) {
                dot(x.len() / ci, x, p, &mut out);
                for (o, y) in out.iter().zip(y.chunks_exact_mut(co)) {
                    y[at..at + n].copy_from_slice(&o[..n]);
                }
            }
        }
        if let Some(b) = &self.b {
            for row in y.chunks_exact_mut(b.len()) {
                row.iter_mut().zip(b).for_each(|(y, b)| *y += b);
            }
        }
    }
}
