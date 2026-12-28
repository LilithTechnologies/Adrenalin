use super::attribute::attribute;
use super::report::{FileReport, LineReport, Segment, Tally, Verdict};
use super::whole::whole_file;
use crate::engine::Mat;
use crate::model::{Model, Output};
use std::collections::BTreeMap;

fn ai_lines(post: &Mat) -> Vec<f32> {
    (0..post.r).map(|i| (1.0 - post.row(i)[0]).clamp(0.0, 1.0)).collect()
}

pub fn report_file(model: &Model, prior: &[f32], code: &[bool], out: &Output, shown: String, per_line: bool) -> FileReport {
    let post = model.posterior(out, prior);
    let ai = ai_lines(&post);
    let verdict: Vec<Verdict> = ai.iter().zip(code).map(|(&p, &c)| match () {
        _ if !c => Verdict::Blank,
        _ if p > model.cal.ai_above => Verdict::Ai,
        _ if p < model.cal.human_below => Verdict::Human,
        _ => Verdict::Uncertain,
    }).collect();

    let top = |i: usize| (1..post.c).max_by(|&a, &b| post.row(i)[a].total_cmp(&post.row(i)[b])).unwrap();
    let mut spans: Vec<(usize, usize, usize)> = Vec::new();
    let mut open = false;
    for i in (0..post.r).filter(|&i| code[i]) {
        if verdict[i] != Verdict::Ai {
            open = false;
            continue;
        }
        let m = top(i);
        match spans.last_mut() {
            Some(s) if open && s.2 == m => s.1 = i,
            _ => spans.push((i, i, m)),
        }
        open = true;
    }
    let mut models = BTreeMap::new();
    let mut author: Vec<Option<String>> = vec![None; post.r];
    let segments = spans.into_iter().map(|(a, b, _)| {
        let used: Vec<usize> = (a..=b).filter(|&i| code[i]).collect();
        let mut mean = vec![0.0f32; post.c];
        for &i in &used {
            mean.iter_mut().zip(post.row(i)).for_each(|(m, p)| *m += p / used.len() as f32);
        }
        let (name, candidates) = attribute(model, &mean, used.len());
        *models.entry(name.clone()).or_insert(0) += used.len();
        used.iter().for_each(|&i| author[i] = Some(name.clone()));
        Segment { start: a + 1, end: b + 1, author: name, ai_probability: (1.0 - mean[0]).clamp(0.0, 1.0), candidates }
    }).collect();

    let count = |v| verdict.iter().filter(|&&x| x == v).count();
    let tally = Tally {
        code: code.iter().filter(|&&c| c).count(),
        expected: ai.iter().zip(code).filter(|(_, &c)| c).map(|(&p, _)| p as f64).sum(),
        ai: count(Verdict::Ai),
        uncertain: count(Verdict::Uncertain),
    };
    let lines = per_line.then(|| (0..post.r).map(|i| LineReport {
        line: i + 1, ai_probability: ai[i], verdict: verdict[i], author: author[i].take(),
    }).collect());
    let (ai_percent, ai_percent_range) = tally.percent();
    let whole_file_ai = out.verdict.map(|v| whole_file(model.cal.file, &ai_lines(&model.posterior(out, &model.prior())), code, v));
    FileReport { path: shown, code_lines: tally.code, ai_percent, ai_percent_range, whole_file_ai, models, segments, lines, tally }
}
