#[derive(Clone, Default)]
pub struct Mat {
    pub r: usize,
    pub c: usize,
    pub v: Vec<f32>,
}

impl Mat {
    pub fn new(r: usize, c: usize) -> Self {
        Mat { r, c, v: vec![0.0; r * c] }
    }
    pub fn row(&self, i: usize) -> &[f32] {
        &self.v[i * self.c..(i + 1) * self.c]
    }
    pub fn row_mut(&mut self, i: usize) -> &mut [f32] {
        &mut self.v[i * self.c..(i + 1) * self.c]
    }
}

pub fn add(x: &mut Mat, y: &Mat) {
    x.v.iter_mut().zip(&y.v).for_each(|(a, b)| *a += b);
}

pub fn softmax(x: &mut [f32]) {
    let top = x.iter().copied().fold(f32::MIN, f32::max);
    let mut sum = 0.0;
    for v in x.iter_mut() {
        *v = (*v - top).exp();
        sum += *v;
    }
    x.iter_mut().for_each(|v| *v /= sum);
}
