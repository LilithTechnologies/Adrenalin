mod fetch;
pub mod model;
pub mod program;
mod replace;
mod signed;
mod store;
#[cfg(test)]
mod tests;
mod version;

pub use replace::clean;
pub use store::Store;
pub use version::Version;

use anyhow::{bail, Error, Result};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_NOTE: usize = 1 << 16;
const DAY: u64 = 86_400;

type Fetch<'a> = &'a dyn Fn(&str, usize) -> Result<Vec<u8>>;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Check,
    Asked,
    Automatic,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Stable,
    Canary,
}

impl FromStr for Channel {
    type Err = Error;

    fn from_str(s: &str) -> Result<Channel> {
        match s {
            "stable" => Ok(Channel::Stable),
            "canary" => Ok(Channel::Canary),
            _ => bail!("the channels are stable and canary"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Newest(String),
    Available(String),
    Installed(String),
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Outcome::Newest(what) => write!(f, "{what} is the newest"),
            Outcome::Available(what) => write!(f, "{what} is available, run `adrenalin update`"),
            Outcome::Installed(what) => write!(f, "{what} installed"),
        }
    }
}

pub fn allowed() -> bool {
    let on = |k| std::env::var_os(k).is_some_and(|v| !v.is_empty() && v != "0" && v != "false");
    !on("ADRENALIN_OFFLINE") && !on("CI")
}

pub fn daily(with_model: bool) {
    let Ok(store) = Store::open() else { return };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut state = store.state();
    if now.abs_diff(state.checked) < DAY {
        return;
    }
    state.checked = now;
    if store.save(&state).is_err() {
        return;
    }
    let program = program::run(Mode::Automatic, None).ok().flatten();
    let model = if with_model { model::run(Mode::Automatic).ok() } else { None };
    for done in [program, model].into_iter().flatten() {
        if let Outcome::Installed(_) = done {
            eprintln!("  {done}, the next scan uses it");
        }
    }
}

pub fn rollback() -> Result<String> {
    let state = Store::open()?.rollback()?;
    Ok(format!("back to model {}, model {} will not be installed by itself again", state.version, state.refused))
}
