use super::report::Candidate;
use crate::model::Model;
use std::collections::BTreeMap;

const MIN_NAMED_LINES: usize = 5;
const NAME_MODEL_AT: f32 = 0.5;
const NAME_FAMILY_AT: f32 = 0.6;

pub fn attribute(model: &Model, mean: &[f32], scored: usize) -> (String, Vec<Candidate>) {
    let ai: f32 = mean[1..].iter().sum::<f32>().max(1e-9);
    let mut order: Vec<usize> = (2..mean.len()).collect();
    order.sort_by(|&a, &b| mean[b].total_cmp(&mean[a]));
    let candidates: Vec<_> = order.iter().take(3).map(|&i| Candidate { name: model.states[i].clone(), probability: mean[i] / ai }).collect();
    let mut family: BTreeMap<&str, f32> = BTreeMap::new();
    for i in 2..mean.len() {
        *family.entry(model.states[i].split('/').next().unwrap()).or_default() += mean[i] / ai;
    }
    let best = family.iter().max_by(|a, b| a.1.total_cmp(b.1));
    let name = match (candidates.first(), best) {
        (Some(c), _) if c.probability >= NAME_MODEL_AT && scored >= MIN_NAMED_LINES => c.name.clone(),
        (_, Some((f, p))) if *p >= NAME_FAMILY_AT => format!("{f}/?"),
        _ => "unknown-ai".to_string(),
    };
    (name, candidates)
}
