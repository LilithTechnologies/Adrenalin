use crate::engine::{add, softmax, Linear, Mat, RmsNorm};

pub struct Hands {
    pub norm: RmsNorm,
    pub assign: Linear,
    pub value: Linear,
    pub out: Linear,
}

impl Hands {
    pub fn run(&self, y: &mut Mat) {
        let z = self.norm.run(y);
        let mut p = self.assign.run(&z);
        for row in p.v.chunks_exact_mut(p.c) {
            softmax(row);
        }
        let v = self.value.run(&z);
        let mut mean = Mat::new(p.c, v.c);
        let mut mass = vec![0.0f32; p.c];
        for i in 0..y.r {
            for (k, &w) in p.row(i).iter().enumerate() {
                mass[k] += w;
                mean.row_mut(k).iter_mut().zip(v.row(i)).for_each(|(m, v)| *m += w * v);
            }
        }
        for (k, m) in mass.iter().enumerate() {
            mean.row_mut(k).iter_mut().for_each(|x| *x /= m + 1e-3);
        }
        let mut back = Mat::new(y.r, v.c);
        for i in 0..y.r {
            for (k, &w) in p.row(i).iter().enumerate() {
                back.row_mut(i).iter_mut().zip(mean.row(k)).for_each(|(b, m)| *b += w * m);
            }
        }
        add(y, &self.out.run(&back));
    }
}
