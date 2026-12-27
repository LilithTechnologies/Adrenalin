use anyhow::{ensure, Context, Result};
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn curl(url: &str, most: usize) -> Result<Vec<u8>> {
    ensure!(url.starts_with("https://"), "updates come over https only");
    let program = match std::env::var_os("SystemRoot") {
        Some(root) if cfg!(windows) => PathBuf::from(root).join("System32").join("curl.exe"),
        _ => "curl".into(),
    };
    let out = Command::new(program)
        .args(["-q", "-fsSL", "--proto", "=https", "--connect-timeout", "5", "--max-time", "120"])
        .args(["--max-filesize", &most.to_string(), "--", url])
        .stdin(Stdio::null())
        .output()
        .context("cannot run curl")?;
    let said = String::from_utf8_lossy(&out.stderr);
    ensure!(out.status.success() || !said.contains("404"), "nothing has been published at {url} yet");
    ensure!(out.status.success(), "cannot fetch {url}: {}", said.trim());
    ensure!(out.stdout.len() <= most, "the download is larger than announced");
    Ok(out.stdout)
}
