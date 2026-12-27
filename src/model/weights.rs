use crate::engine::{BiScan, Linear, Mat, RmsNorm};
use anyhow::{bail, ensure, Context, Result};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct TensorInfo {
    dtype: String,
    shape: Vec<usize>,
    data_offsets: [usize; 2],
}

pub struct Weights(HashMap<String, Mat>);

impl Weights {
    pub fn take(&mut self, k: &str) -> Result<Mat> {
        self.0.remove(k).with_context(|| format!("missing tensor {k}"))
    }
    pub fn vec(&mut self, k: &str) -> Result<Vec<f32>> {
        Ok(self.take(k)?.v)
    }
    pub fn linear(&mut self, k: &str) -> Result<Linear> {
        Ok(Linear::new(self.take(&format!("{k}.weight"))?, self.0.remove(&format!("{k}.bias")).map(|m| m.v)))
    }
    pub fn norm(&mut self, k: &str) -> Result<RmsNorm> {
        Ok(RmsNorm(self.vec(&format!("{k}.weight"))?))
    }
    pub fn biscan(&mut self, k: &str) -> Result<BiScan> {
        Ok(BiScan {
            n1: self.norm(&format!("{k}.n1"))?,
            n2: self.norm(&format!("{k}.n2"))?,
            inp: self.linear(&format!("{k}.inp"))?,
            out: self.linear(&format!("{k}.out"))?,
            up: self.linear(&format!("{k}.up"))?,
            down: self.linear(&format!("{k}.down"))?,
        })
    }
}

pub fn parse(raw: &[u8]) -> Result<(HashMap<String, String>, Weights)> {
    ensure!(raw.len() > 8, "model file is truncated");
    let n = u64::from_le_bytes(raw[..8].try_into()?) as usize;
    let head = raw.get(8..n.saturating_add(8)).context("model file is truncated")?;
    let body = &raw[8 + n..];
    let mut head: HashMap<String, serde_json::Value> = serde_json::from_slice(head)?;
    let meta = serde_json::from_value(head.remove("__metadata__").context("model has no metadata; use `python -m adrenalin.export`")?)?;
    let mut out = HashMap::new();
    let mut scales = HashMap::new();
    for (k, v) in head {
        let t: TensorInfo = serde_json::from_value(v)?;
        let data = body.get(t.data_offsets[0]..t.data_offsets[1]).context("model file is truncated")?;
        let v: Vec<f32> = match t.dtype.as_str() {
            "F32" => data.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect(),
            "I8" => data.iter().map(|&b| b as i8 as f32).collect(),
            d => bail!("{k}: unsupported dtype {d}"),
        };
        let (r, c) = match t.shape[..] {
            [n] => (1, n),
            [r, c] => (r, c),
            _ => bail!("{k}: unexpected shape {:?}", t.shape),
        };
        ensure!(r.checked_mul(c) == Some(v.len()), "{k}: size does not match shape");
        match k.strip_suffix("#scale") {
            Some(base) => drop(scales.insert(base.to_string(), v)),
            None => drop(out.insert(k, Mat { r, c, v })),
        }
    }
    for (k, s) in scales {
        let m = out.get_mut(&k).with_context(|| format!("scale without tensor {k}"))?;
        ensure!(m.r == s.len() && m.c > 0, "{k}: wrong number of scales");
        for (row, s) in m.v.chunks_exact_mut(m.c).zip(s) {
            row.iter_mut().for_each(|x| *x *= s);
        }
    }
    Ok((meta, Weights(out)))
}
