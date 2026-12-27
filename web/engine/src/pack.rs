use crate::engine::Mat;
use crate::model::Output;
use crate::scan::analyse::Read;
use anyhow::{ensure, Context, Result};

const HEAD: usize = 16;

pub fn pack(read: &Read) -> Vec<u8> {
    let (code, o) = read;
    let mut out = Vec::with_capacity(HEAD + code.len() * 5 + o.evidence.v.len() * 4);
    out.extend((code.len() as u32).to_le_bytes());
    out.extend((o.evidence.c as u32).to_le_bytes());
    out.extend((o.verdict.is_some() as u32).to_le_bytes());
    out.extend(o.verdict.unwrap_or(0.0).to_le_bytes());
    o.hazard.iter().chain(&o.evidence.v).for_each(|x| out.extend(x.to_le_bytes()));
    out.extend(code.iter().map(|&c| c as u8));
    out
}

pub fn unpack(raw: &[u8]) -> Result<Read> {
    let word = |i: usize| -> Result<[u8; 4]> { Ok(raw.get(i * 4..i * 4 + 4).context("cut short")?.try_into()?) };
    let (n, c) = (u32::from_le_bytes(word(0)?) as usize, u32::from_le_bytes(word(1)?) as usize);
    let floats = n.checked_mul(c + 1).and_then(|k| k.checked_mul(4)).context("too large")?;
    ensure!(raw.len() == HEAD + floats + n, "wrong size");
    let (numbers, code) = raw[HEAD..].split_at(floats);
    let mut hazard: Vec<f32> = numbers.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    let evidence = hazard.split_off(n);
    let verdict = (word(2)?[0] == 1).then_some(f32::from_le_bytes(word(3)?));
    Ok((code.iter().map(|&b| b == 1).collect(), Output { evidence: Mat { r: n, c, v: evidence }, hazard, verdict }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comes_back_unchanged() {
        for verdict in [None, Some(-1.5)] {
            let o = Output { evidence: Mat { r: 2, c: 3, v: vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0] }, hazard: vec![0.5, -0.5], verdict };
            let raw = pack(&(vec![true, false], o));
            let (code, o) = unpack(&raw).unwrap();
            assert_eq!((code, o.hazard, o.evidence.v, o.verdict), (vec![true, false], vec![0.5, -0.5], vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], verdict));
            assert!(unpack(&raw[..raw.len() - 1]).is_err());
        }
    }
}
