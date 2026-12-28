fn log_odds(p: f32) -> f32 {
    let p = p.clamp(1e-6, 1.0 - 1e-6);
    (p / (1.0 - p)).ln()
}

pub fn whole_file(weights: Option<[f32; 3]>, ai: &[f32], code: &[bool], verdict: f32) -> f32 {
    let [lines, whole, offset] = weights.unwrap_or([0.0, 1.0, 0.0]);
    let judged = ai.iter().zip(code).filter(|(_, &is_code)| is_code);
    let (sum, n) = judged.fold((0.0, 0.0f32), |(sum, n), (&p, _)| (sum + log_odds(p), n + 1.0));
    1.0 / (1.0 + (-(lines * sum / n.max(1.0) + whole * verdict + offset)).exp())
}
