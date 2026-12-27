use super::{Model, Output};
use crate::engine::softmax;
use crate::par;

const SHARE_MODEL: f32 = 0.5;

impl Model {
    pub fn prior(&self) -> Vec<f32> {
        let mut pi = self.log_prior.clone();
        softmax(&mut pi);
        pi[1..].iter_mut().for_each(|p| *p *= self.cal.ai_bias.exp());
        let total: f32 = pi.iter().sum();
        pi.iter_mut().for_each(|p| *p = (*p / total).max(1e-9));
        pi
    }

    pub fn project_prior(&self, files: &[(&[bool], &Output)]) -> Vec<f32> {
        let base = self.prior();
        let k = self.cal.pooling;
        let mut pi = base.clone();
        if files.len() < 2 || k <= 0.0 {
            return pi;
        }
        for _ in 0..3 {
            let mixes: Vec<Vec<f32>> = par::map(files, |(code, o)| {
                let post = self.posterior(o, &pi);
                let mut mix = vec![0.0f32; post.c];
                for i in (0..post.r).filter(|&i| code[i]) {
                    mix.iter_mut().zip(post.row(i)).for_each(|(m, p)| *m += p);
                }
                let total: f32 = mix.iter().sum();
                mix.iter_mut().for_each(|m| *m /= total.max(1e-6));
                mix
            });
            for (c, p) in pi.iter_mut().enumerate() {
                *p = k * base[c] + mixes.iter().map(|m| m[c]).sum::<f32>();
            }
            let total: f32 = pi.iter().sum();
            let (ai, base_ai): (f32, f32) = (pi[1..].iter().sum(), base[1..].iter().sum());
            for (p, b) in pi[1..].iter_mut().zip(&base[1..]) {
                *p = SHARE_MODEL * *p + (1.0 - SHARE_MODEL) * ai * b / base_ai;
            }
            pi.iter_mut().for_each(|p| *p = (*p / total).max(1e-9));
        }
        pi
    }
}
