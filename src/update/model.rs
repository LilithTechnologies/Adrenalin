use super::signed::{open, plain, public_key, verify};
use super::{fetch, Fetch, Mode, Outcome, Store, MAX_NOTE};
use crate::model::Model;
use anyhow::{bail, ensure, Context, Result};
use ed25519_compact::PublicKey;
use serde::{Deserialize, Serialize};

const ENGINE: u32 = 1;
const MAX_MODEL: usize = 64 << 20;
pub const URL: &str = "https://ai-cdn-02.lilith.re/adrenalin";
pub const KEY: &str = match option_env!("ADRENALIN_UPDATE_KEY") {
    Some(key) => key,
    None => "2d4431e1ef86e059f9b6e05edce5334d34fb512c6bd357fa4559b4e576f1ba09",
};

#[derive(Deserialize, Serialize)]
pub struct Release {
    pub version: u64,
    pub engine: u32,
    pub file: String,
    pub size: usize,
    pub signature: String,
}

pub fn step(store: &Store, key: &PublicKey, mode: Mode, fetch: Fetch) -> Result<Outcome> {
    let release: Release = open(&fetch(&format!("{URL}/latest.json"), MAX_NOTE).context("no model to download")?, key)?;
    let state = store.state();
    let name = |version: u64| format!("model {version}");
    let outdated = store.model().is_some() && release.version <= state.version;
    if outdated || mode == Mode::Automatic && release.version <= state.refused {
        return Ok(Outcome::Newest(name(state.version)));
    }
    if release.engine > ENGINE {
        bail!("model {} needs a newer version of adrenalin itself", release.version);
    }
    if mode == Mode::Check {
        return Ok(Outcome::Available(name(release.version)));
    }
    ensure!(plain(&release.file) && release.size <= MAX_MODEL, "unreasonable release note");
    let data = fetch(&format!("{URL}/{}", release.file), release.size)?;
    ensure!(data.len() == release.size, "the download is incomplete");
    verify(key, &data, &release.signature)?;
    Model::load(&data).context("the new model does not load")?;
    store.install(&data, release.version)?;
    Ok(Outcome::Installed(name(release.version)))
}

pub fn run(mode: Mode) -> Result<Outcome> {
    step(&Store::open()?, &public_key(KEY)?, mode, &fetch::curl)
}
