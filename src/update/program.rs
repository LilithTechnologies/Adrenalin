use super::signed::{open, plain, public_key, verify};
use super::{fetch, replace, Channel, Fetch, Mode, Outcome, Store, Version, MAX_NOTE};
use crate::build::{self, ORIGIN};
use anyhow::{ensure, Context, Result};
use ed25519_compact::PublicKey;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

const MAX_PROGRAM: usize = 64 << 20;

#[derive(Deserialize, Serialize)]
pub struct Asset {
    pub file: String,
    pub size: usize,
    pub signature: String,
}

#[derive(Deserialize, Serialize)]
pub struct Release {
    pub version: String,
    pub files: BTreeMap<String, Asset>,
}

pub struct Installed<'a> {
    pub version: Version,
    pub target: &'a str,
    pub path: &'a Path,
}

fn note_url(repo: &str, channel: Channel) -> String {
    match channel {
        Channel::Stable => format!("https://github.com/{repo}/releases/latest/download/program.json"),
        Channel::Canary => format!("https://github.com/{repo}/releases/download/channel-canary/program.json"),
    }
}

pub fn step(repo: &str, key: &PublicKey, have: &Installed, channel: Channel, switched: bool, mode: Mode, fetch: Fetch) -> Result<Outcome> {
    let release: Release = open(&fetch(&note_url(repo, channel), MAX_NOTE)?, key)?;
    let version: Version = release.version.parse()?;
    let name = |version: Version| format!("adrenalin {version}");
    let wanted = if switched { version != have.version } else { version > have.version };
    if !wanted {
        return Ok(Outcome::Newest(name(have.version)));
    }
    if mode == Mode::Check {
        return Ok(Outcome::Available(name(version)));
    }
    let asset = release.files.get(have.target).with_context(|| format!("adrenalin {version} has no build for {}", have.target))?;
    ensure!(plain(&asset.file) && asset.size <= MAX_PROGRAM, "unreasonable release note");
    let data = fetch(&format!("https://github.com/{repo}/releases/download/v{version}/{}", asset.file), asset.size)?;
    ensure!(data.len() == asset.size, "the download is incomplete");
    verify(key, &data, &asset.signature)?;
    replace::program(have.path, &data, &release.version)?;
    Ok(Outcome::Installed(name(version)))
}

pub fn run(mode: Mode, switch: Option<Channel>) -> Result<Option<Outcome>> {
    let (Some(origin), Some(version)) = (ORIGIN, build::version()) else {
        ensure!(switch.is_none(), "this build does not update itself, so it has no channel");
        return Ok(None);
    };
    let store = Store::open()?;
    let own = if version.is_canary() { Channel::Canary } else { Channel::Stable };
    let saved = store.state().channel.unwrap_or(own);
    let channel = switch.unwrap_or(saved);
    let path = std::env::current_exe()?.canonicalize()?;
    let have = Installed { version, target: origin.target, path: &path };
    let done = step(origin.repo, &public_key(origin.key)?, &have, channel, channel != saved, mode, &fetch::curl)?;
    if mode != Mode::Check && store.state().channel != Some(channel) {
        let mut state = store.state();
        state.channel = Some(channel);
        store.save(&state)?;
    }
    Ok(Some(done))
}
