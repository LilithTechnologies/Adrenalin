use anyhow::{ensure, Context, Result};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

fn old(path: &Path) -> PathBuf {
    beside(path, ".old")
}

fn fresh(path: &Path) -> PathBuf {
    let kind = if cfg!(windows) { ".new.exe" } else { ".new" };
    beside(path, &format!(".{}{kind}", std::process::id()))
}

#[cfg(unix)]
fn executable(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn executable(_: &Path) -> std::io::Result<()> {
    Ok(())
}

fn starts(path: &Path, version: &str) -> Result<()> {
    let out = Command::new(path).arg("--version").stdin(Stdio::null()).output().context("the new program does not start")?;
    let said = String::from_utf8_lossy(&out.stdout);
    ensure!(out.status.success() && said.trim() == format!("adrenalin {version}"), "the new program does not work here");
    Ok(())
}

fn swap(path: &Path, new: &Path) -> Result<()> {
    if cfg!(not(windows)) {
        return std::fs::rename(new, path).context("cannot replace the program");
    }
    let old = old(path);
    let _ = std::fs::remove_file(&old);
    std::fs::rename(path, &old).context("cannot move the old program aside")?;
    std::fs::rename(new, path).inspect_err(|_| {
        let _ = std::fs::rename(&old, path);
    }).context("cannot replace the program")
}

pub fn program(path: &Path, data: &[u8], version: &str) -> Result<()> {
    let new = fresh(path);
    let done = std::fs::write(&new, data)
        .and_then(|()| executable(&new))
        .with_context(|| format!("cannot write next to {}", path.display()))
        .and_then(|()| starts(&new, version))
        .and_then(|()| swap(path, &new));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

pub fn clean() {
    if let (true, Ok(path)) = (cfg!(windows), std::env::current_exe()) {
        let _ = std::fs::remove_file(old(&path));
    }
}
