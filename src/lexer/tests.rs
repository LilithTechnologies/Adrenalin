use super::*;

#[test]
fn line_endings() {
    assert_eq!(split_lines(b"a\r\nb\rc\n"), vec![b"a", b"b", b"c"]);
    assert_eq!(split_lines(b"\xef\xbb\xbfa\n\n"), vec![&b"a"[..], b""]);
    assert!(split_lines(b"").is_empty());
}

#[test]
fn classes_years_and_recency() {
    let l = lex(&[b"  x1 == 2024;  ", b"x1"]);
    let text: Vec<_> = l.ids.iter().map(|&i| {
        let (b, c) = l.table[i as usize];
        (c, String::from_utf8(b.iter().copied().take_while(|&b| b != 0).collect()).unwrap())
    }).collect();
    let want = [(1, "  "), (2, "x1"), (11, "=="), (9, "2000"), (5, ";"), (0, "\n"), (2, "x1"), (0, "\n")];
    assert_eq!(text, want.map(|(c, s)| (c, s.to_string())));
    assert_eq!(l.recency, [0, 0, 0, 0, 0, 0, 3, 2]);
}
