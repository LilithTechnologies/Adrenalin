use anyhow::{bail, ensure, Context, Result};
use ed25519_compact::{KeyPair, Seed};
use serde_json::{json, Map, Value};
use std::io::Write;
use std::path::Path;

const ENGINE: u32 = 1;
const USAGE: &str = "\
usage: release keygen <secret file>
       release public <secret file>
       release model <secret file> <model> <version> <folder>
       release program <secret file> <version> <folder>";

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

fn sign(key: &KeyPair, data: &[u8]) -> String {
    hex(key.sk.sign(data, None).as_ref())
}

fn read_key(path: &str) -> Result<KeyPair> {
    let s = std::fs::read_to_string(path).context("cannot read the secret file")?;
    let s = s.trim();
    ensure!(s.len() == 64 && s.is_ascii(), "that is not a secret file made by keygen");
    let seed = (0..32).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16)).collect::<Result<Vec<_>, _>>()?;
    Ok(KeyPair::from_seed(Seed::from_slice(&seed).ok().context("bad seed")?))
}

fn write_note(key: &KeyPair, body: Value, path: &Path) -> Result<()> {
    let body = body.to_string();
    let note = json!({ "signature": sign(key, body.as_bytes()), "body": body });
    Ok(std::fs::write(path, serde_json::to_string_pretty(&note)?)?)
}

fn keygen(path: &str) -> Result<()> {
    let seed = Seed::generate();
    let mut f = std::fs::File::options().write(true).create_new(true).open(path).context("the secret file must not exist yet")?;
    writeln!(f, "{}", hex(seed.as_ref()))?;
    println!("public key: {}", hex(KeyPair::from_seed(seed).pk.as_ref()));
    println!("Keep a backup of {path} offline. Whoever has it can ship updates, and without it nobody can.");
    Ok(())
}

fn model(key: &KeyPair, model: &str, version: u64, out: &Path) -> Result<()> {
    let data = std::fs::read(model).context("cannot read the model")?;
    let file = format!("adrenalin-{version}.model");
    std::fs::create_dir_all(out)?;
    ensure!(!out.join(&file).exists(), "{file} is already there, use a new version number");
    std::fs::write(out.join(&file), &data)?;
    let body = json!({ "version": version, "engine": ENGINE, "file": file, "size": data.len(), "signature": sign(key, &data) });
    write_note(key, body, &out.join("latest.json"))?;
    println!("{file} ({:.1} MB) and latest.json are in {}", data.len() as f64 / 1e6, out.display());
    Ok(())
}

fn program(key: &KeyPair, version: &str, dir: &Path) -> Result<()> {
    let mut files = Map::new();
    for entry in std::fs::read_dir(dir)? {
        let file = entry?.file_name().into_string().ok().context("odd file name")?;
        let Some(target) = file.strip_prefix("adrenalin-") else { continue };
        let target = target.strip_suffix(".exe").unwrap_or(target).to_string();
        let data = std::fs::read(dir.join(&file))?;
        files.insert(target, json!({ "file": file, "size": data.len(), "signature": sign(key, &data) }));
    }
    ensure!(!files.is_empty(), "no adrenalin-<target> files in {}", dir.display());
    println!("adrenalin {version} for {}", files.keys().cloned().collect::<Vec<_>>().join(", "));
    write_note(key, json!({ "version": version, "files": files }), &dir.join("program.json"))
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        ["keygen", path] => keygen(path),
        ["public", key] => {
            println!("{}", hex(read_key(key)?.pk.as_ref()));
            Ok(())
        }
        ["model", key, file, version, out] => {
            let version = version.parse().context("the version is a whole number, larger each time")?;
            model(&read_key(key)?, file, version, Path::new(out))
        }
        ["program", key, version, dir] => program(&read_key(key)?, version, Path::new(dir)),
        _ => bail!(USAGE),
    }
}
