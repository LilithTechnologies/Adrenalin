use crate::engine::{Linear, Mat};

pub struct WholeFile {
    pub gate: Linear,
    pub out: Linear,
}

impl WholeFile {
    pub fn run(&self, y: &Mat, code: &[bool]) -> f32 {
        let g = self.gate.run(y).v;
        let lines = || (0..y.r).filter(|&i| code[i]);
        let top = lines().map(|i| g[i]).fold(f32::MIN, f32::max);
        let mut both = Mat::new(1, 2 * y.c);
        let (picked, mean) = both.v.split_at_mut(y.c);
        let (mut a, mut b) = (0.0, 0.0);
        for i in lines() {
            let w = (g[i] - top).exp();
            (a, b) = (a + w, b + 1.0);
            picked.iter_mut().zip(y.row(i)).for_each(|(s, x)| *s += w * x);
            mean.iter_mut().zip(y.row(i)).for_each(|(s, x)| *s += x);
        }
        picked.iter_mut().for_each(|x| *x /= f32::max(a, 1e-6));
        mean.iter_mut().for_each(|x| *x /= f32::max(b, 1e-6));
        self.out.run(&both).v[0]
    }
}
