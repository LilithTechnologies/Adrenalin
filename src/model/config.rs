use serde::Deserialize;

#[derive(Deserialize)]
pub struct Shape {
    pub lex_layers: usize,
    pub line_layers: usize,
    #[serde(default = "default_share")]
    pub share: String,
    #[serde(default)]
    pub verdict: bool,
}

fn default_share() -> String {
    "hands".into()
}

#[derive(Deserialize)]
pub struct ConfigFile {
    pub model: Shape,
    pub states: Vec<String>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Calibration {
    pub temperature: f32,
    pub ai_bias: f32,
    pub ai_above: f32,
    pub human_below: f32,
    #[serde(default = "default_pooling")]
    pub pooling: f32,
    #[serde(default)]
    pub file: Option<[f32; 3]>,
}

fn default_pooling() -> f32 {
    1.0
}
