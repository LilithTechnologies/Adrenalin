mod analyse;
mod attribute;
mod collect;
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
use analyse::read_file;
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
    let files_skipped = read.iter().filter(|r| r.is_none()).count();
    let prior = model.project_prior(&read.iter().flatten().map(|(c, o)| (&c[..], o)).collect::<Vec<_>>());
    let mut files: Vec<FileReport> = par::map(&paths.iter().zip(&read).collect::<Vec<_>>(), |(p, r)| {
        let (code, out) = r.as_ref()?;
        let shown = p.strip_prefix(base).unwrap_or(p).to_string_lossy().replace('\\', "/");
        Some(report_file(model, &prior, code, out, shown, per_line))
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
        root: root.display().to_string(), files_scanned: files.len(), files_skipped, code_lines: total.code,
        ai_percent, ai_percent_range, models, files,
    }
}
