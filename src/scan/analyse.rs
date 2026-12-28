use crate::engine::Mat;
use crate::lexer::{lex, split_lines};
use crate::model::{Model, Output};
use std::path::Path;

const MAX_BYTES: u64 = 1_000_000;
const WINDOW: usize = 1024;
const CONTEXT: usize = 128;

pub type Read = (Vec<bool>, Output);

pub fn analyse(model: &Model, lines: &[&[u8]]) -> (Vec<bool>, Output) {
    let n = lines.len();
    let (mut code, mut ev, mut hz) = (Vec::with_capacity(n), Vec::new(), Vec::with_capacity(n));
    let mut at = 0;
    let (mut whole, mut weight) = (None, 0.0f32);
    while at < n {
        let end = if n - at <= WINDOW + CONTEXT { n } else { at + WINDOW };
        let (lo, hi) = (at.saturating_sub(CONTEXT), (end + CONTEXT).min(n));
        let l = lex(&lines[lo..hi]);
        let o = model.run(&l);
        ev.extend_from_slice(&o.evidence.v[(at - lo) * o.evidence.c..(end - lo) * o.evidence.c]);
        hz.extend_from_slice(&o.hazard[at - lo..end - lo]);
        code.extend_from_slice(&l.code[at - lo..end - lo]);
        if let Some(v) = o.verdict {
            let k = l.code[at - lo..end - lo].iter().filter(|&&c| c).count() as f32;
            whole = Some(whole.unwrap_or(0.0) + k * v);
            weight += k;
        }
        at = end;
    }
    let c = model.states.len();
    (code, Output { evidence: Mat { r: n, c, v: ev }, hazard: hz, verdict: whole.map(|v: f32| v / weight.max(1.0)) })
}

pub fn read(model: &Model, src: &[u8]) -> Option<Read> {
    if src.len() as u64 > MAX_BYTES {
        return None;
    }
    let lines = split_lines(src);
    if src.contains(&0) || lines.is_empty() || src.len() / lines.len() > 400 {
        return None;
    }
    let (code, out) = analyse(model, &lines);
    code.contains(&true).then_some((code, out))
}

pub fn read_file(model: &Model, path: &Path) -> Option<Read> {
    if std::fs::metadata(path).ok()?.len() > MAX_BYTES {
        return None;
    }
    read(model, &std::fs::read(path).ok()?)
}
