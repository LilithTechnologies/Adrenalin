use super::config::{Calibration, ConfigFile};
use super::hands::Hands;
use super::verdict::WholeFile;
use super::weights::parse;
use super::Model;
use anyhow::{bail, Context, Result};

impl Model {
    pub fn load(raw: &[u8]) -> Result<Self> {
        let (meta, mut w) = parse(raw)?;
        let cfg: ConfigFile = serde_json::from_str(meta.get("config").context("no config in model")?)?;
        let cal: Calibration = serde_json::from_str(meta.get("calibration").context("model is not calibrated")?)?;
        let model = Model {
            byte: w.take("byte.weight")?,
            lex1: w.linear("lex1")?,
            lex2: w.linear("lex2")?,
            cls: w.take("cls.weight")?,
            rec: w.take("rec.weight")?,
            lex_layers: (0..cfg.model.lex_layers).map(|i| w.biscan(&format!("lex_layers.{i}"))).collect::<Result<_>>()?,
            pool_norm: w.norm("pool_norm")?,
            pool_gate: w.linear("pool_gate")?,
            pool_out: w.linear("pool_out")?,
            length: w.take("length.weight")?,
            line_layers: (0..cfg.model.line_layers).map(|i| w.biscan(&format!("line_layers.{i}"))).collect::<Result<_>>()?,
            hands: match cfg.model.share.as_str() {
                "none" => None,
                "hands" => Some(Hands {
                    norm: w.norm("hands.norm")?,
                    assign: w.linear("hands.assign")?,
                    value: w.linear("hands.value")?,
                    out: w.linear("hands.out")?,
                }),
                other => bail!("this model shares evidence by {other}, which needs another version of adrenalin"),
            },
            verdict: if cfg.model.verdict {
                Some(WholeFile { gate: w.linear("verdict.gate")?, out: w.linear("verdict.out")? })
            } else {
                None
            },
            head_norm: w.norm("head_norm")?,
            evidence: w.linear("evidence")?,
            hazard: w.linear("hazard")?,
            log_prior: w.vec("log_prior")?,
            states: cfg.states,
            cal,
        };
        model.check().context("this model does not fit this version of adrenalin")?;
        Ok(model)
    }
}
