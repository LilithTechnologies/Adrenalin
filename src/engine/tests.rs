use super::kernel::{dot_plain, PANEL, ROWS};
use super::math::exp;
use super::{Linear, Mat};

#[test]
fn linear_is_a_matrix_product() {
    let mut seed = 1u32;
    let mut next = || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed >> 16) as f32 / 65536.0 - 0.5 };
    for (rows, ci, co) in [(1, 1, 1), (5, 3, 15), (6, 7, 16), (7, 16, 17), (61, 9, 33), (130, 40, 5)] {
        let w = Mat { r: co, c: ci, v: (0..co * ci).map(|_| next()).collect() };
        let b: Vec<f32> = (0..co).map(|_| next()).collect();
        let x = Mat { r: rows, c: ci, v: (0..rows * ci).map(|_| next()).collect() };
        let y = Linear::new(w.clone(), Some(b.clone())).run(&x);
        let mut out = [[0.0; PANEL]; ROWS];
        for i in 0..rows {
            for o in 0..co {
                let want: f32 = b[o] + x.row(i).iter().zip(w.row(o)).map(|(a, b)| a * b).sum::<f32>();
                assert!((y.row(i)[o] - want).abs() < 1e-4, "{rows} {ci} {co}");
            }
        }
        let l = Linear::new(w.clone(), None);
        dot_plain::<1>(x.row(0), &l.w.v[..PANEL * ci], &mut out);
        assert!((out[0][0] + b[0] - y.row(0)[0]).abs() < 1e-4);
    }
}

#[test]
fn exp_is_accurate() {
    for i in -8000..8000 {
        let x = i as f32 * 0.01;
        assert!((exp(x) / x.exp() - 1.0).abs() < 2e-6, "{x}");
    }
}
