use super::{Model, Output};
use crate::engine::Mat;

impl Model {
    pub fn posterior(&self, o: &Output, pi: &[f32]) -> Mat {
        let (n, s) = (o.evidence.r, o.evidence.c);

        let mut g = o.evidence.clone();
        for row in g.v.chunks_exact_mut(s) {
            let top = row.iter().copied().fold(f32::MIN, f32::max);
            row.iter_mut().for_each(|e| *e = ((*e - top) / self.cal.temperature).exp());
        }
        let h: Vec<f32> = o.hazard.iter().enumerate()
            .map(|(i, x)| if i == 0 { 1.0 } else { (1.0 / (1.0 + (-x).exp())).clamp(1e-6, 1.0 - 1e-6) }).collect();
        let mut alpha = Mat::new(n, s);
        let mut scale = vec![0.0f32; n];
        let mut prev = pi.to_vec();
        for i in 0..n {
            let mut z = 0.0;
            for c in 0..s {
                prev[c] = g.v[i * s + c] * ((1.0 - h[i]) * prev[c] + h[i] * pi[c]);
                z += prev[c];
            }
            prev.iter_mut().for_each(|a| *a /= z);
            alpha.row_mut(i).copy_from_slice(&prev);
            scale[i] = z;
        }
        let mut beta = vec![1.0f32; s];
        for i in (0..n).rev() {
            alpha.row_mut(i).iter_mut().zip(&beta).for_each(|(a, b)| *a *= b);
            let mut mix = 0.0;
            for c in 0..s {
                beta[c] *= g.v[i * s + c] / scale[i];
                mix += pi[c] * beta[c];
            }
            beta.iter_mut().for_each(|b| *b = (1.0 - h[i]) * *b + h[i] * mix);
        }
        alpha
    }
}
