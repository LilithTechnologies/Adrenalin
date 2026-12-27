use super::style::{author, fit, printable, Style};
use crate::lexer::split_lines;
use crate::scan::{FileReport, Verdict};
use std::io::{Result, Write};

const AUTHOR: usize = 26;

pub fn lines(out: &mut impl Write, f: &FileReport, src: &[u8], style: &Style) -> Result<()> {
    let title = format!("{:.0}%", f.ai_percent);
    writeln!(out, "\n  {}  {}\n", style.bold(printable(&f.path)), style.share(f.ai_percent, title))?;
    let mut before = None;
    for (l, text) in f.lines.iter().flatten().zip(split_lines(src)) {
        let blank = l.verdict == Verdict::Blank;
        let percent = if blank { String::new() } else { format!("{:.0}%", 100.0 * l.ai_probability) };
        let mark = if blank { " " } else { "▌" };
        let who = l.author.as_deref().filter(|a| before != Some(*a)).map_or(String::new(), author);
        if !blank {
            before = l.author.as_deref();
        }
        let mut code = printable(&String::from_utf8_lossy(text));
        if style.live {
            code = fit(&code, style.width.saturating_sub(AUTHOR + 20));
        }
        writeln!(
            out, "  {} {} {} {} {code}",
            style.dim(format!("{:>5}", l.line)), style.verdict(l.verdict, format!("{percent:>4}")),
            style.dim(format!("{:<AUTHOR$}", fit(&who, AUTHOR))), style.verdict(l.verdict, mark),
        )?;
    }
    Ok(())
}
