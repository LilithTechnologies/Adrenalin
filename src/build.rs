use crate::update::Version;

pub struct Origin {
    pub repo: &'static str,
    pub target: &'static str,
    pub key: &'static str,
}

pub const ORIGIN: Option<Origin> = match (option_env!("ADRENALIN_REPO"), option_env!("ADRENALIN_TARGET"), option_env!("ADRENALIN_PROGRAM_KEY")) {
    (Some(repo), Some(target), Some(key)) => Some(Origin { repo, target, key }),
    _ => None,
};

pub fn name() -> &'static str {
    option_env!("ADRENALIN_VERSION").unwrap_or(concat!(env!("CARGO_PKG_VERSION"), "-dev"))
}

pub fn version() -> Option<Version> {
    name().parse().ok()
}
