use anyhow::{Context, Error, Result};
use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version {
    release: [u32; 3],
    canary: Option<u32>,
}

impl Version {
    pub fn is_canary(&self) -> bool {
        self.canary.is_some()
    }
}

impl FromStr for Version {
    type Err = Error;

    fn from_str(s: &str) -> Result<Version> {
        let (release, canary) = match s.split_once("-canary.") {
            Some((release, n)) => (release, Some(n.parse()?)),
            None => (s, None),
        };
        let parts = release.split('.').map(str::parse).collect::<Result<Vec<u32>, _>>()?;
        let release = parts.try_into().ok().context("a version has three numbers")?;
        Ok(Version { release, canary })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Version) -> Ordering {
        let rank = |v: &Version| (v.release, v.canary.is_none(), v.canary);
        rank(self).cmp(&rank(other))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Version) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let [major, minor, patch] = self.release;
        write!(f, "{major}.{minor}.{patch}")?;
        match self.canary {
            Some(n) => write!(f, "-canary.{n}"),
            None => Ok(()),
        }
    }
}
