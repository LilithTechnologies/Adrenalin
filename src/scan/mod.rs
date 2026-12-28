pub mod analyse;
mod attribute;
pub mod collect;
mod file;
mod report;
#[cfg(test)]
mod tests;
mod whole;

pub use analyse::analyse;
pub use collect::collect;
pub use report::{FileReport, Report, Verdict};

use crate::model::Model;
use crate::par;
use analyse::{read_file, Read};
use file::report_file;
use report::Tally;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub fn scan(model: &Model, root: &Path, paths: &[PathBuf], per_line: bool, tick: &(dyn Fn() + Sync)) -> Report {
    let base = if root.is_file() { root.parent().unwrap_or(root) } else { root };
    let read: Vec<_> = par::map(paths, |p| {
        let read = read_file(model, p);
        tick();
        read
    });
    let shown = paths.iter().map(|p| p.strip_prefix(base).unwrap_or(p).to_string_lossy().replace('\\', "/"));
    judge(model, root.display().to_string(), shown.zip(read).collect(), per_line)
}

pub fn judge(model: &Model, root: String, read: Vec<(String, Option<Read>)>, per_line: bool) -> Report {
    let files_skipped = read.iter().filter(|r| r.1.is_none()).count();
    let prior = model.project_prior(&read.iter().filter_map(|r| r.1.as_ref()).map(|(c, o)| (&c[..], o)).collect::<Vec<_>>());
    let mut files: Vec<FileReport> = par::map(&read, |(shown, r)| {
        let (code, out) = r.as_ref()?;
        Some(report_file(model, &prior, code, out, shown.clone(), per_line))
    }).into_iter().flatten().collect();
    files.sort_by(|a, b| {
        let rank = |f: &FileReport| (f.ai_percent.round() as u32, f.code_lines);
        rank(b).cmp(&rank(a)).then_with(|| a.path.cmp(&b.path))
    });
    let mut total = Tally::default();
    let mut models = BTreeMap::new();
    for f in &files {
        total.code += f.tally.code;
        total.expected += f.tally.expected;
        total.ai += f.tally.ai;
        total.uncertain += f.tally.uncertain;
        for (k, v) in &f.models {
            *models.entry(k.clone()).or_insert(0) += v;
        }
    }
    let (ai_percent, ai_percent_range) = total.percent();
    Report {
        root, files_scanned: files.len(), files_skipped, code_lines: total.code,
        ai_percent, ai_percent_range, models, files,
    }
}
