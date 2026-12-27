mod check;
mod config;
mod forward;
mod hands;
mod load;
mod posterior;
mod prior;
#[cfg(test)]
pub mod tests;
mod verdict;
mod weights;

use crate::engine::{BiScan, Linear, Mat, RmsNorm};
use config::Calibration;
use hands::Hands;
use verdict::WholeFile;

const LENGTH_EDGES: [usize; 8] = [2, 3, 5, 9, 17, 33, 65, 129];

pub struct Model {
    byte: Mat,
    lex1: Linear,
    lex2: Linear,
    cls: Mat,
    rec: Mat,
    lex_layers: Vec<BiScan>,
    pool_norm: RmsNorm,
    pool_gate: Linear,
    pool_out: Linear,
    length: Mat,
    line_layers: Vec<BiScan>,
    hands: Option<Hands>,
    verdict: Option<WholeFile>,
    head_norm: RmsNorm,
    evidence: Linear,
    hazard: Linear,
    log_prior: Vec<f32>,
    pub states: Vec<String>,
    pub cal: Calibration,
}

pub struct Output {
    pub evidence: Mat,
    pub hazard: Vec<f32>,
    pub verdict: Option<f32>,
}
