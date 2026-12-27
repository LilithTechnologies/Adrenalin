pub fn glob(p: &[u8], s: &[u8], start: bool, fuel: &mut u32) -> bool {
    if *fuel == 0 {
        return false;
    }
    *fuel -= 1;
    let Some(&c) = p.first() else { return s.is_empty() };
    if start && p == b"**" {
        return !s.is_empty();
    }
    if start && p.starts_with(b"**/") {
        let rest = &p[3..];
        return glob(rest, s, true, fuel) || (0..s.len()).any(|i| s[i] == b'/' && glob(rest, &s[i + 1..], true, fuel));
    }
    match c {
        b'*' => {
            let rest = &p[p.iter().take_while(|&&c| c == b'*').count()..];
            let far = s.iter().position(|&c| c == b'/').unwrap_or(s.len());
            (0..=far).any(|i| glob(rest, &s[i..], false, fuel))
        }
        b'?' => s.first().is_some_and(|&c| c != b'/') && glob(&p[1..], &s[1..], false, fuel),
        b'[' => {
            let Some(&x) = s.first() else { return false };
            let not = matches!(p.get(1), Some(b'!' | b'^'));
            let mut i = 1 + not as usize;
            let (first, mut hit) = (i, false);
            loop {
                let Some(&a) = p.get(i) else { return false };
                if a == b']' && i > first {
                    break;
                }
                let a = if a == b'\\' { i += 1; *p.get(i).unwrap_or(&b'\\') } else { a };
                if p.get(i + 1) == Some(&b'-') && p.get(i + 2).is_some_and(|&b| b != b']') {
                    hit |= (a..=p[i + 2]).contains(&x);
                    i += 3;
                } else {
                    hit |= a == x;
                    i += 1;
                }
            }
            hit != not && x != b'/' && glob(&p[i + 1..], &s[1..], false, fuel)
        }
        _ => {
            let (c, n) = if c == b'\\' && p.len() > 1 { (p[1], 2) } else { (c, 1) };
            s.first() == Some(&c) && glob(&p[n..], &s[1..], c == b'/', fuel)
        }
    }
}
