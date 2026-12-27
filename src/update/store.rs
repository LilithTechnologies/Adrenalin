use super::Channel;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const CURRENT: &str = "adrenalin.model";
const PREVIOUS: &str = "previous.model";
const STATE: &str = "update.json";

#[derive(Deserialize, Serialize, Default)]
pub struct State {
    pub version: u64,
    pub previous: u64,
    pub refused: u64,
    pub checked: u64,
    #[serde(default)]
    pub channel: Option<Channel>,
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn at(dir: &Path) -> Store {
        Store { dir: dir.to_path_buf() }
    }

    pub fn open() -> Result<Store> {
        let var = |k| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let base = if cfg!(windows) {
            var("LOCALAPPDATA")
        } else if cfg!(target_os = "macos") {
            var("HOME").map(|h| h.join("Library/Application Support"))
        } else {
            var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share")))
        };
        Ok(Store::at(&base.context("no place to keep models, set HOME")?.join("adrenalin")))
    }

    pub fn model(&self) -> Option<PathBuf> {
        Some(self.dir.join(CURRENT)).filter(|p| p.exists())
    }

    pub fn state(&self) -> State {
        std::fs::read(self.dir.join(STATE)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self, state: &State) -> Result<()> {
        self.put(STATE, &serde_json::to_vec(state)?)
    }

    pub fn install(&self, data: &[u8], version: u64) -> Result<()> {
        if let Some(old) = self.model() {
            self.put(PREVIOUS, &std::fs::read(old)?)?;
        }
        self.put(CURRENT, data)?;
        let mut state = self.state();
        state.previous = state.version;
        state.version = version;
        self.save(&state)
    }

    pub fn rollback(&self) -> Result<State> {
        let old = std::fs::read(self.dir.join(PREVIOUS)).context("there is no earlier model")?;
        self.put(CURRENT, &old)?;
        std::fs::remove_file(self.dir.join(PREVIOUS))?;
        let mut state = self.state();
        state.refused = state.refused.max(state.version);
        state.version = state.previous;
        self.save(&state)?;
        Ok(state)
    }

    fn put(&self, name: &str, data: &[u8]) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let part = self.dir.join(format!("{name}.{}.part", std::process::id()));
        std::fs::write(&part, data)
            .and_then(|()| std::fs::rename(&part, self.dir.join(name)))
            .inspect_err(|_| {
                let _ = std::fs::remove_file(&part);
            })
            .with_context(|| format!("cannot write to {}", self.dir.display()))
    }
}
