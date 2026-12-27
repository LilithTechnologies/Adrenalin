use crate::ui::Style;
use crate::update::Channel;
use anyhow::{bail, ensure, Context, Result};
use std::ffi::OsString;
use std::path::PathBuf;

const SCAN: &[(&str, &str)] = &[
    ("--json", "machine-readable output"),
    ("--lines", "show every line, as for a single file"),
    ("--top <n>", "files to list, 15 unless given"),
    ("--fail-above <pct>", "exit with status 2 above this AI percentage"),
    ("--threads <n>", "worker threads, all cores unless given"),
    ("--model <file>", "use a model of your own"),
];
const UPDATE: &[(&str, &str)] = &[
    ("--check", "only say what is new"),
    ("--rollback", "go back to the previous model and stay there"),
    ("--channel <name>", "switch between stable and canary"),
];
const NOTE: [&str; 2] = [
    "A scan looks for updates at most once a day, after showing its result.",
    "Nothing about you or your code is sent. ADRENALIN_OFFLINE=1 turns this off.",
];

pub fn help(style: &Style) -> String {
    let mut out = format!("\n  {}  finds AI-written code, down to the line and the model\n", style.accent("adrenalin"));
    for (usage, options) in [("adrenalin scan <path>", SCAN), ("adrenalin update", UPDATE)] {
        out += &format!("\n  {}\n", style.bold(usage));
        for (name, text) in options {
            out += &format!("    {name:<20} {}\n", style.dim(text));
        }
    }
    out + &NOTE.map(|line| format!("\n  {}", style.dim(line))).concat() + "\n\n"
}

#[derive(Default)]
pub struct Args {
    pub cmd: String,
    pub path: Option<PathBuf>,
    pub model: Option<PathBuf>,
    pub json: bool,
    pub lines: bool,
    pub top: Option<usize>,
    pub fail_above: Option<f32>,
    pub threads: Option<usize>,
    pub check: bool,
    pub rollback: bool,
    pub channel: Option<Channel>,
}

pub fn parse(args: impl Iterator<Item = OsString>) -> Result<Args> {
    let mut a = Args::default();
    let mut args = args.peekable();
    let mut only_paths = false;
    while let Some(raw) = args.next() {
        let text = raw.to_string_lossy().into_owned();
        if only_paths || !text.starts_with('-') || text == "-" {
            if a.cmd.is_empty() {
                a.cmd = text;
            } else {
                ensure!(a.path.is_none(), "one path at a time: {text} is one too many");
                a.path = Some(raw.into());
            }
            continue;
        }
        let (name, given) = match text.split_once('=') {
            Some((n, v)) => (n.to_string(), Some(v.to_string())),
            None => (text, None),
        };
        let mut value = || -> Result<OsString> {
            given.clone().map(OsString::from).or_else(|| args.next()).with_context(|| format!("{name} needs a value"))
        };
        fn number<T: std::str::FromStr>(name: &str, v: OsString) -> Result<T> {
            v.to_str().and_then(|v| v.parse().ok()).with_context(|| format!("{name} needs a number"))
        }
        match name.as_str() {
            "--model" => a.model = Some(value()?.into()),
            "--top" => a.top = Some(number(&name, value()?)?),
            "--fail-above" => a.fail_above = Some(number(&name, value()?)?),
            "--threads" => a.threads = Some(number(&name, value()?)?),
            "--channel" => a.channel = Some(value()?.to_string_lossy().parse()?),
            _ if given.is_some() => bail!("{name} takes no value, or does not exist"),
            "--json" => a.json = true,
            "--lines" => a.lines = true,
            "--check" => a.check = true,
            "--rollback" => a.rollback = true,
            "--" => only_paths = true,
            "-h" | "--help" => a.cmd = "help".into(),
            "-V" | "--version" => a.cmd = "version".into(),
            _ => bail!("unknown option {name}, see adrenalin --help"),
        }
    }
    Ok(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments() {
        let p = |s: &str| parse(s.split(' ').map(OsString::from));
        let a = p("--model m scan src --top=3 --fail-above 12.5 --json").unwrap();
        assert!(a.cmd == "scan" && a.json && !a.lines && a.top == Some(3) && a.fail_above == Some(12.5));
        assert!(a.path == Some("src".into()) && a.model == Some("m".into()));
        assert_eq!(p("update --channel canary").unwrap().channel, Some(Channel::Canary));
        assert_eq!(p("scan -- --odd").unwrap().path, Some("--odd".into()));
        for bad in ["scan a b", "scan a --top", "scan a --top x", "scan a --what", "scan a --json=1", "update --channel beta"] {
            assert!(p(bad).is_err(), "{bad}");
        }
    }
}
