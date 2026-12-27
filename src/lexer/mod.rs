#[cfg(test)]
mod tests;

pub const MAX_LEXEME: usize = 16;
pub const MAX_LINE_LEXEMES: usize = 256;
pub const N_RECENCY: u32 = 16;
pub const N_CLASSES: usize = 12;
const SPACED: u8 = 6;

pub type Bytes16 = [u8; MAX_LEXEME];

#[derive(Default)]
pub struct Lexed {
    pub table: Vec<(Bytes16, u8)>,
    pub ids: Vec<u32>,
    pub recency: Vec<u8>,
    pub line_off: Vec<usize>,
    pub code: Vec<bool>,
}

pub fn split_lines(src: &[u8]) -> Vec<&[u8]> {
    let src = src.strip_prefix(b"\xef\xbb\xbf").unwrap_or(src);
    let mut out = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < src.len() {
        match src[i] {
            b'\n' => out.push(&src[start..i]),
            b'\r' => {
                out.push(&src[start..i]);
                if src.get(i + 1) == Some(&b'\n') {
                    i += 1;
                }
            }
            _ => {
                i += 1;
                continue;
            }
        }
        i += 1;
        start = i;
    }
    if start < src.len() {
        out.push(&src[start..]);
    }
    out
}

fn blank(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | 0x0b | 0x0c)
}

fn word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn next(s: &[u8]) -> (u8, usize) {
    let run = |f: &dyn Fn(u8) -> bool| s.iter().take(MAX_LEXEME).take_while(|&&b| f(b)).count();
    match s[0] {
        b if blank(b) => (1, run(&blank)),
        b if b.is_ascii_digit() => (3, run(&word)),
        b if word(b) => (2, run(&word)),
        b if b >= 0x80 => (4, run(&|b| b >= 0x80)),
        b => (5, run(&|x| x == b)),
    }
}

fn is_year(x: &[u8]) -> bool {
    x.len() == 4 && (x.starts_with(b"19") || x.starts_with(b"20")) && x[2..].iter().all(u8::is_ascii_digit)
}

pub fn is_code_line(line: &[u8]) -> bool {
    line.iter().any(|&b| b >= 0x80 || b.is_ascii_alphanumeric())
}

pub fn lex(lines: &[&[u8]]) -> Lexed {
    use std::collections::HashMap;
    let mut out = Lexed { line_off: vec![0], ..Default::default() };
    let mut index: HashMap<(Bytes16, u8), u32> = HashMap::new();
    let mut last: HashMap<Bytes16, usize> = HashMap::new();
    for line in lines {
        let mut push = |class: u8, x: &[u8]| {
            let mut key = [0u8; MAX_LEXEME];
            key[..x.len()].copy_from_slice(x);
            let at = out.ids.len();
            let id = *index.entry((key, class)).or_insert_with(|| {
                out.table.push((key, class));
                out.table.len() as u32 - 1
            });
            let bucket = last.insert(key, at).map_or(0, |seen| usize::BITS - (at - seen).leading_zeros());
            out.ids.push(id);
            out.recency.push(bucket.min(N_RECENCY - 1) as u8);
        };
        let end = line.iter().rposition(|&b| !blank(b)).map_or(0, |i| i + 1);
        let mut rest = &line[..end];
        let (mut n, mut spaced) = (0, 0);
        while !rest.is_empty() && n < MAX_LINE_LEXEMES - 1 {
            let (class, len) = next(rest);
            let x = &rest[..len];
            if x == b" " && n > 0 {
                spaced = SPACED;
                rest = &rest[1..];
                continue;
            }
            push(class + std::mem::take(&mut spaced), if class == 3 && is_year(x) { b"2000" } else { x });
            rest = &rest[len..];
            n += 1;
        }
        push(0, b"\n");
        out.line_off.push(out.ids.len());
        out.code.push(is_code_line(line));
    }
    out
}
