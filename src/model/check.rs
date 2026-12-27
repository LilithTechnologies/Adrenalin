use super::{Model, LENGTH_EDGES};
use crate::engine::{BiScan, Linear, Mat, RmsNorm};
use crate::lexer::{MAX_LEXEME, N_CLASSES, N_RECENCY};
use anyhow::{ensure, Result};

fn mat(name: &str, m: &Mat, r: usize, c: usize) -> Result<()> {
    ensure!((m.r, m.c) == (r, c), "{name} is {}x{}, expected {r}x{c}", m.r, m.c);
    Ok(())
}

fn linear(name: &str, l: &Linear, i: usize, o: usize) -> Result<()> {
    mat(name, &l.w, o, i)?;
    ensure!(l.b.as_ref().is_none_or(|b| b.len() == o), "{name} has a bias of the wrong size");
    Ok(())
}

fn norm(name: &str, n: &RmsNorm, d: usize) -> Result<()> {
    ensure!(n.0.len() == d, "{name} has {} channels, expected {d}", n.0.len());
    Ok(())
}

fn scans(name: &str, layers: &[BiScan], d: usize) -> Result<()> {
    for l in layers {
        norm(name, &l.n1, d)?;
        norm(name, &l.n2, d)?;
        linear(name, &l.inp, d, 3 * d)?;
        linear(name, &l.out, d, d)?;
        linear(name, &l.up, d, 4 * d)?;
        linear(name, &l.down, 2 * d, d)?;
    }
    Ok(())
}

impl Model {
    pub fn check(&self) -> Result<()> {
        let (d, e, s) = (self.lex2.w.r, self.pool_out.w.r, self.states.len());
        ensure!(d > 0 && e > 0 && self.byte.c > 0 && s > 1, "empty network");
        mat("byte", &self.byte, 257, self.byte.c)?;
        linear("lex1", &self.lex1, MAX_LEXEME * self.byte.c, self.lex1.w.r)?;
        linear("lex2", &self.lex2, self.lex1.w.r, d)?;
        mat("cls", &self.cls, N_CLASSES, d)?;
        mat("rec", &self.rec, N_RECENCY as usize, d)?;
        scans("lex_layers", &self.lex_layers, d)?;
        norm("pool_norm", &self.pool_norm, d)?;
        linear("pool_gate", &self.pool_gate, d, d)?;
        linear("pool_out", &self.pool_out, 2 * d, e)?;
        mat("length", &self.length, LENGTH_EDGES.len() + 1, e)?;
        scans("line_layers", &self.line_layers, e)?;
        if let Some(h) = &self.hands {
            norm("hands.norm", &h.norm, e)?;
            linear("hands.assign", &h.assign, e, h.assign.w.r)?;
            linear("hands.value", &h.value, e, h.value.w.r)?;
            linear("hands.out", &h.out, h.value.w.r, e)?;
        }
        if let Some(v) = &self.verdict {
            linear("verdict.gate", &v.gate, e, 1)?;
            linear("verdict.out", &v.out, 2 * e, 1)?;
        }
        norm("head_norm", &self.head_norm, e)?;
        linear("evidence", &self.evidence, e, s)?;
        linear("hazard", &self.hazard, e, 1)?;
        ensure!(self.log_prior.len() == s, "log_prior has the wrong size");
        Ok(())
    }
}
