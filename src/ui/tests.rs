use super::progress::bar;
use super::style::{duration, fit, fit_path, number, printable, Style};
use super::summary::split;

#[test]
fn text() {
    assert_eq!([number(7), number(1234), number(1234567)], ["7", "1,234", "1,234,567"]);
    assert_eq!([fit("abcdef", 4), fit("abc", 4)], ["abc…", "abc"]);
    assert_eq!([fit_path("src/deep/file.rs", 8), fit_path("a.rs", 8)], ["…file.rs", "a.rs"]);
    assert_eq!([duration(1.25), duration(59.0), duration(61.0)], ["1.2s", "59s", "1m 01s"]);
    assert_eq!(printable("a\x1b[31m\tb\r"), "a\u{fffd}[31m    b\u{fffd}");
}

#[test]
fn bars_keep_their_width() {
    let plain = Style { colour: false, live: false, width: 80 };
    for i in 0..=100 {
        assert_eq!(split((i as f32 * 0.6, i as f32), 10).iter().sum::<usize>(), 10);
        assert_eq!(bar(&plain, i, 100, 32).chars().count(), 32);
    }
    assert_eq!(bar(&plain, 0, 0, 5), "─────");
}
