use super::mat::Mat;

pub struct RmsNorm(pub Vec<f32>);

impl RmsNorm {
    pub fn run(&self, x: &Mat) -> Mat {
        let mut y = x.clone();
        self.apply(&x.v, &mut y.v);
        y
    }

    pub fn apply(&self, x: &[f32], y: &mut [f32]) {
        let d = self.0.len();
        for (x, y) in x.chunks_exact(d).zip(y.chunks_exact_mut(d)) {
            let mut lanes = [0.0f32; 8];
            for c in x.chunks(8) {
                lanes.iter_mut().zip(c).for_each(|(l, v)| *l += v * v);
            }
            let k = 1.0 / (lanes.iter().sum::<f32>() / d as f32 + 1e-6).sqrt();
            y.iter_mut().zip(x).zip(&self.0).for_each(|((y, x), w)| *y = x * k * w);
        }
    }
}
