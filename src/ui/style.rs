use super::terminal::{self, Stream};
use crate::scan::Verdict;
use std::fmt::Display;
use std::io::IsTerminal;

pub struct Style {
    pub colour: bool,
    pub live: bool,
    pub width: usize,
}

fn set(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|v| !v.is_empty() && v != "0")
}

impl Style {
    fn new(live: bool, stream: Stream) -> Style {
        let wanted = set("CLICOLOR_FORCE") || live && !std::env::var("TERM").is_ok_and(|t| t == "dumb");
        let colour = wanted && !set("NO_COLOR") && terminal::enable_colour(stream);
        Style { colour, live: live && colour, width: terminal::width(stream) }
    }

    pub fn stdout() -> Style {
        Style::new(std::io::stdout().is_terminal(), Stream::Out)
    }

    pub fn stderr() -> Style {
        Style::new(std::io::stderr().is_terminal(), Stream::Err)
    }

    fn paint(&self, code: &str, text: impl Display) -> String {
        if self.colour { format!("\x1b[{code}m{text}\x1b[0m") } else { text.to_string() }
    }

    pub fn bold(&self, text: impl Display) -> String {
        self.paint("1", text)
    }

    pub fn dim(&self, text: impl Display) -> String {
        self.paint("38;5;244", text)
    }

    pub fn accent(&self, text: impl Display) -> String {
        self.paint("1;38;5;205", text)
    }

    pub fn error(&self, text: impl Display) -> String {
        self.paint("1;38;5;203", text)
    }

    pub fn verdict(&self, verdict: Verdict, text: impl Display) -> String {
        match verdict {
            Verdict::Ai => self.paint("38;5;204", text),
            Verdict::Uncertain => self.paint("38;5;221", text),
            Verdict::Human => self.paint("38;5;115", text),
            Verdict::Blank => self.dim(text),
        }
    }

    pub fn share(&self, percent: f32, text: impl Display) -> String {
        let verdict = match percent {
            p if p >= 60.0 => Verdict::Ai,
            p if p >= 25.0 => Verdict::Uncertain,
            _ => Verdict::Human,
        };
        self.verdict(verdict, text)
    }
}

pub fn number(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn printable(text: &str) -> String {
    text.replace('\t', "    ").chars().map(|c| if c.is_control() { '\u{fffd}' } else { c }).collect()
}

pub fn fit(text: &str, width: usize) -> String {
    let n = text.chars().count();
    if n <= width {
        return text.to_string();
    }
    text.chars().take(width.saturating_sub(1)).chain(['…']).collect()
}

pub fn fit_path(path: &str, width: usize) -> String {
    let n = path.chars().count();
    if n <= width {
        return path.to_string();
    }
    ['…'].into_iter().chain(path.chars().skip(n + 1 - width.max(1))).collect()
}

pub fn author(name: &str) -> String {
    match name.strip_suffix("/?") {
        Some(family) => format!("{family} (model unsure)"),
        None if name == "unknown-ai" => "unknown AI model".to_string(),
        None => name.to_string(),
    }
}

pub fn duration(seconds: f32) -> String {
    match seconds {
        s if s < 10.0 => format!("{s:.1}s"),
        s if s < 60.0 => format!("{s:.0}s"),
        s => format!("{}m {:02}s", s as u32 / 60, s as u32 % 60),
    }
}
