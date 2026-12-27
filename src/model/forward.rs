use super::{Model, Output, LENGTH_EDGES};
use crate::engine::{pool, silu_all, Mat};
use crate::lexer::{Lexed, MAX_LEXEME};

impl Model {
    pub fn run(&self, l: &Lexed) -> Output {
        let mut x = self.embed(l);
        for layer in &self.lex_layers {
            layer.run(&mut x);
        }
        let mut y = self.pool(l, &x);
        for (i, layer) in self.line_layers.iter().enumerate() {
            layer.run(&mut y);
            if i + 1 == self.line_layers.len() / 2 {
                if let Some(hands) = &self.hands {
                    hands.run(&mut y);
                }
            }
        }
        let y = self.head_norm.run(&y);
        let mut evidence = self.evidence.run(&y);
        for i in 0..y.r {
            if !l.code[i] {
                evidence.row_mut(i).fill(0.0);
            }
        }
        let verdict = self.verdict.as_ref().map(|v| v.run(&y, &l.code));
        Output { evidence, hazard: self.hazard.run(&y).v, verdict }
    }

    fn embed(&self, l: &Lexed) -> Mat {
        let t = l.ids.len();
        let db = self.byte.c;
        let mut bytes = Mat::new(l.table.len(), MAX_LEXEME * db);
        for (i, (x, _)) in l.table.iter().enumerate() {
            let row = bytes.row_mut(i);
            for (j, &b) in x.iter().enumerate().take_while(|(_, &b)| b != 0) {
                row[j * db..(j + 1) * db].copy_from_slice(self.byte.row(b as usize + 1));
            }
        }
        let mut z = self.lex1.run(&bytes);
        silu_all(&mut z.v);
        let mut table = self.lex2.run(&z);
        for (i, &(_, c)) in l.table.iter().enumerate() {
            table.row_mut(i).iter_mut().zip(self.cls.row(c as usize)).for_each(|(a, b)| *a += b);
        }
        let d = table.c;
        let mut x = Mat::new(t, d);
        for i in 0..t {
            let (a, b) = (table.row(l.ids[i] as usize), self.rec.row(l.recency[i] as usize));
            for ((x, a), b) in x.row_mut(i).iter_mut().zip(a).zip(b) {
                *x = a + b;
            }
        }
        x
    }

    fn pool(&self, l: &Lexed, x: &Mat) -> Mat {
        let (n, d) = (l.code.len(), x.c);
        let x = self.pool_norm.run(x);
        let g = self.pool_gate.run(&x);
        let mut p = Mat::new(n, 2 * d);
        for i in 0..n {
            let (mean, max) = p.row_mut(i).split_at_mut(d);
            max.fill(-1e4);
            let mut den = vec![0.0f32; d];
            for j in l.line_off[i]..l.line_off[i + 1] {
                pool(mean, &mut den, max, x.row(j), g.row(j));
            }
            mean.iter_mut().zip(&den).for_each(|(m, d)| *m /= d + 1e-3);
        }
        let mut y = self.pool_out.run(&p);
        for i in 0..n {
            let len = l.line_off[i + 1] - l.line_off[i];
            let bucket = LENGTH_EDGES.iter().take_while(|&&b| len >= b).count();
            y.row_mut(i).iter_mut().zip(self.length.row(bucket)).for_each(|(a, b)| *a += b);
        }
        y
    }
}
