use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    Ai,
    Human,
    Uncertain,
    Blank,
}

#[derive(Serialize, Clone)]
pub struct Candidate {
    pub name: String,
    pub probability: f32,
}

#[derive(Serialize)]
pub struct Segment {
    pub start: usize,
    pub end: usize,
    pub author: String,
    pub ai_probability: f32,
    pub candidates: Vec<Candidate>,
}

#[derive(Serialize)]
pub struct FileReport {
    pub path: String,
    pub code_lines: usize,
    pub ai_percent: f32,
    pub ai_percent_range: (f32, f32),
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whole_file_ai: Option<f32>,
    pub models: BTreeMap<String, usize>,
    pub segments: Vec<Segment>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines: Option<Vec<LineReport>>,
    #[serde(skip)]
    pub tally: Tally,
}

#[derive(Serialize)]
pub struct LineReport {
    pub line: usize,
    pub ai_probability: f32,
    pub verdict: Verdict,
    pub author: Option<String>,
}

#[derive(Default, Clone, Copy)]
pub struct Tally {
    pub code: usize,
    pub expected: f64,
    pub ai: usize,
    pub uncertain: usize,
}

#[derive(Serialize)]
pub struct Report {
    pub root: String,
    pub files_scanned: usize,
    pub files_skipped: usize,
    pub code_lines: usize,
    pub ai_percent: f32,
    pub ai_percent_range: (f32, f32),
    pub models: BTreeMap<String, usize>,
    pub files: Vec<FileReport>,
}

impl Tally {
    pub fn percent(&self) -> (f32, (f32, f32)) {
        let pc = |x: f64| (100.0 * x / self.code.max(1) as f64) as f32;
        let (lo, hi) = (pc(self.ai as f64), pc((self.ai + self.uncertain) as f64));
        (pc(self.expected), (lo.min(pc(self.expected)), hi.max(pc(self.expected))))
    }
}
