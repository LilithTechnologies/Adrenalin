use super::style::{author, duration, fit, fit_path, number, printable, Style};
use crate::scan::{FileReport, Report, Verdict};
use std::cmp::Reverse;
use std::io::{Result, Write};
use std::time::Duration;

const MODELS: usize = 8;
const MODEL_BAR: usize = 20;
const FILE_BAR: usize = 10;

pub fn split(range: (f32, f32), width: usize) -> [usize; 3] {
    let ai = (range.0 / 100.0 * width as f32).round() as usize;
    let unsure = ((range.1 / 100.0 * width as f32).round() as usize).clamp(ai, width) - ai;
    [ai, unsure, width - ai - unsure]
}

fn meter(style: &Style, range: (f32, f32), width: usize) -> String {
    let [ai, unsure, human] = split(range, width);
    [
        style.verdict(Verdict::Ai, "█".repeat(ai)),
        style.verdict(Verdict::Uncertain, "▓".repeat(unsure)),
        style.verdict(Verdict::Human, "░".repeat(human)),
    ].concat()
}

fn headline(out: &mut impl Write, r: &Report, style: &Style) -> Result<()> {
    let (lo, hi) = r.ai_percent_range;
    let percent = style.share(r.ai_percent, style.bold(format!("{:.1}%", r.ai_percent)));
    writeln!(out, "  {percent} {}  {}", style.bold("AI-written"), style.dim(format!("between {lo:.0}% and {hi:.0}%")))?;
    writeln!(out, "\n  {}", meter(style, r.ai_percent_range, (style.width - 4).min(64)))?;
    let key = |v, mark, name, share: f32| format!("{} {name} {}", style.verdict(v, mark), style.dim(format!("{share:.0}%")));
    writeln!(
        out, "  {}   {}   {}",
        key(Verdict::Ai, "█", "AI", lo), key(Verdict::Uncertain, "▓", "unsure", hi - lo), key(Verdict::Human, "░", "human", 100.0 - hi),
    )?;
    let judged: Vec<f32> = r.files.iter().filter_map(|f| f.whole_file_ai).collect();
    if judged.len() > 1 {
        let ai = judged.iter().filter(|&&p| p > 0.5).count();
        writeln!(out, "\n  {} of {} files look AI-written as a whole", style.bold(number(ai)), number(judged.len()))?;
    }
    Ok(())
}

fn models(out: &mut impl Write, r: &Report, style: &Style) -> Result<()> {
    let mut models: Vec<_> = r.models.iter().map(|(m, &n)| (m, n)).collect();
    models.sort_by_key(|&(_, n)| Reverse(n));
    let Some(&(_, most)) = models.first() else { return Ok(()) };
    let total: usize = models.iter().map(|m| m.1).sum();
    writeln!(out, "\n  {}", style.bold("Written by"))?;
    for (name, n) in models.iter().take(MODELS) {
        let bar = "▬".repeat((n * MODEL_BAR).div_ceil(most.max(1)));
        let share = 100.0 * *n as f32 / total as f32;
        let share = if share < 1.0 { "<1%".to_string() } else { format!("{share:.0}%") };
        writeln!(out, "  {:<30} {}{} {share:>4}  {}", fit(&author(name), 30), style.accent(&bar), " ".repeat(MODEL_BAR - bar.chars().count()), style.dim(format!("{} lines", number(*n))))?;
    }
    if models.len() > MODELS {
        writeln!(out, "  {}", style.dim(format!("and {} more", models.len() - MODELS)))?;
    }
    Ok(())
}

fn file(out: &mut impl Write, f: &FileReport, style: &Style, wide: usize) -> Result<()> {
    let who = f.models.iter().max_by_key(|(_, &n)| n).map_or(String::new(), |(m, _)| author(m));
    let percent = style.share(f.ai_percent, format!("{:>4.0}%", f.ai_percent));
    let path = fit_path(&printable(&f.path), wide);
    let pad = " ".repeat(wide - path.chars().count());
    writeln!(out, "  {} {percent}  {path}{pad}  {}  {}", meter(style, f.ai_percent_range, FILE_BAR), style.dim(format!("{:>7}", number(f.code_lines))), style.dim(who))
}

pub fn summary(out: &mut impl Write, r: &Report, style: &Style, top: usize, took: Duration) -> Result<()> {
    writeln!(out, "\n  {}  {}\n", style.accent("adrenalin"), style.dim(printable(&r.root)))?;
    if r.files.is_empty() {
        return writeln!(out, "  No source code found here.\n");
    }
    headline(out, r, style)?;
    models(out, r, style)?;
    if r.files.len() > 1 && top > 0 {
        let longest = r.files.iter().take(top).map(|f| printable(&f.path).chars().count()).max().unwrap_or(0);
        let wide = longest.max(4).min(style.width.saturating_sub(60).max(24));
        writeln!(out, "\n  {}{}  {}", style.bold("Files"), " ".repeat(wide + 15), style.dim("lines"))?;
        for f in r.files.iter().take(top) {
            file(out, f, style, wide)?;
        }
        if r.files.len() > top {
            writeln!(out, "  {}", style.dim(format!("and {} more, see --top or --json", number(r.files.len() - top))))?;
        }
    }
    let plural = if r.files_scanned == 1 { "file" } else { "files" };
    let mut end = format!("{} {plural}, {} lines, {}", number(r.files_scanned), number(r.code_lines), duration(took.as_secs_f32()));
    if r.files_skipped > 0 {
        end += &format!(", {} skipped", number(r.files_skipped));
    }
    writeln!(out, "\n  {}\n", style.dim(end))
}
