use super::model::{self, Release, KEY, URL};
use super::program::{self, Asset, Installed};
use super::signed::public_key;
use super::store::{Store, CURRENT};
use super::{Channel, Mode, Outcome, Version};
use crate::model::tests::tiny;
use anyhow::{Context, Result};
use ed25519_compact::{KeyPair, Seed};
use std::collections::HashMap;
use std::path::PathBuf;

type Files = HashMap<String, Vec<u8>>;

struct Setup {
    dir: PathBuf,
    key: KeyPair,
}

impl Setup {
    fn new(name: &str) -> Setup {
        let dir = std::env::temp_dir().join(format!("adrenalin-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Setup { dir, key: pair(1) }
    }

    fn run(&self, files: &Files, mode: Mode) -> Result<Outcome> {
        model::step(&Store::at(&self.dir), &self.key.pk, mode, &|url, most| {
            let name = url.strip_prefix(URL).and_then(|u| u.strip_prefix('/')).unwrap();
            let data = files.get(name).context("404")?;
            Ok(data[..data.len().min(most)].to_vec())
        })
    }

    fn held(&self) -> Option<Vec<u8>> {
        std::fs::read(self.dir.join(CURRENT)).ok()
    }
}

impl Drop for Setup {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn pair(seed: u8) -> KeyPair {
    KeyPair::from_seed(Seed::new([seed; 32]))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

fn release(key: &KeyPair, version: u64, engine: u32, model: &[u8]) -> Files {
    let sign = |d: &[u8]| hex(key.sk.sign(d, None).as_ref());
    let r = Release { version, engine, file: format!("{version}.model"), size: model.len(), signature: sign(model) };
    let body = serde_json::to_string(&r).unwrap();
    let note = serde_json::json!({ "signature": sign(body.as_bytes()), "body": body });
    HashMap::from([("latest.json".into(), note.to_string().into_bytes()), (r.file, model.to_vec())])
}

#[test]
fn built_in_key_is_valid() {
    assert!(public_key(KEY).is_ok());
}

#[test]
fn installs_and_never_goes_back_in_time() {
    let s = Setup::new("install");
    let (one, two) = (tiny(1.0), tiny(2.0));
    assert_eq!(s.run(&release(&s.key, 1, 1, &one), Mode::Check).unwrap(), Outcome::Available("model 1".into()));
    assert!(s.held().is_none());
    assert_eq!(s.run(&release(&s.key, 1, 1, &one), Mode::Asked).unwrap(), Outcome::Installed("model 1".into()));
    assert_eq!(s.run(&release(&s.key, 2, 1, &two), Mode::Automatic).unwrap(), Outcome::Installed("model 2".into()));
    assert_eq!(s.run(&release(&s.key, 1, 1, &one), Mode::Asked).unwrap(), Outcome::Newest("model 2".into()));
    assert_eq!(s.held().unwrap(), two);
}

#[test]
fn refuses_anything_not_genuine() {
    let s = Setup::new("refuse");
    let (one, two) = (tiny(1.0), tiny(2.0));
    s.run(&release(&s.key, 1, 1, &one), Mode::Asked).unwrap();

    assert!(s.run(&release(&pair(2), 2, 1, &two), Mode::Asked).is_err());
    let mut swapped = release(&s.key, 2, 1, &two);
    swapped.insert("2.model".into(), one.clone());
    assert!(s.run(&swapped, Mode::Asked).is_err());
    let mut cut = release(&s.key, 2, 1, &two);
    cut.insert("2.model".into(), two[..two.len() - 1].to_vec());
    assert!(s.run(&cut, Mode::Asked).is_err());
    assert!(s.run(&release(&s.key, 2, 1, b"signed, but not a model"), Mode::Asked).is_err());
    assert!(s.run(&release(&s.key, 2, 2, &two), Mode::Asked).unwrap_err().to_string().contains("newer version"));
    assert_eq!(s.held().unwrap(), one);
}

#[test]
fn rollback_sticks_until_something_newer() {
    let s = Setup::new("rollback");
    let (one, two) = (tiny(1.0), tiny(2.0));
    s.run(&release(&s.key, 1, 1, &one), Mode::Asked).unwrap();
    s.run(&release(&s.key, 2, 1, &two), Mode::Asked).unwrap();
    let store = Store::at(&s.dir);
    store.rollback().unwrap();
    assert_eq!(s.held().unwrap(), one);
    assert!(store.rollback().is_err());
    s.run(&release(&s.key, 2, 1, &two), Mode::Automatic).unwrap();
    assert_eq!(s.held().unwrap(), one);
    s.run(&release(&s.key, 3, 1, &two), Mode::Automatic).unwrap();
    assert_eq!(s.held().unwrap(), two);
}

#[test]
fn versions_are_ordered() {
    let v = |s: &str| s.parse::<Version>().unwrap();
    let sorted = ["0.1.0-canary.1", "0.1.0-canary.2", "0.1.0-canary.10", "0.1.0", "0.1.1-canary.1", "0.2.0", "1.0.0"];
    assert!(sorted.windows(2).all(|w| v(w[0]) < v(w[1])));
    assert!(sorted.iter().all(|s| v(s).to_string() == *s));
    assert!(["", "1.0", "1.0.0-dev", "1.0.0.0", "1.0.x"].iter().all(|s| s.parse::<Version>().is_err()));
}

fn program_release(key: &KeyPair, version: &str, signed: &[u8], sent: &[u8]) -> Files {
    let sign = |d: &[u8]| hex(key.sk.sign(d, None).as_ref());
    let asset = Asset { file: "app".into(), size: sent.len(), signature: sign(signed) };
    let body = serde_json::to_string(&program::Release { version: version.into(), files: [("here".into(), asset)].into() }).unwrap();
    let note = serde_json::json!({ "signature": sign(body.as_bytes()), "body": body });
    HashMap::from([("program.json".into(), note.to_string().into_bytes()), ("app".into(), sent.to_vec())])
}

#[test]
fn programs_update_only_forwards_and_only_if_genuine() {
    let s = Setup::new("program");
    std::fs::create_dir_all(&s.dir).unwrap();
    let path = s.dir.join("app");
    std::fs::write(&path, b"old").unwrap();
    let run = |files: &Files, have: &str, switched, mode| {
        let have = Installed { version: have.parse().unwrap(), target: "here", path: &path };
        program::step("o/r", &s.key.pk, &have, Channel::Stable, switched, mode, &|url, _| {
            files.get(url.rsplit('/').next().unwrap()).cloned().context("404")
        })
    };
    let good = program_release(&s.key, "0.2.0", b"new", b"new");
    assert_eq!(run(&good, "0.1.0", false, Mode::Check).unwrap(), Outcome::Available("adrenalin 0.2.0".into()));
    assert_eq!(run(&good, "0.2.0", false, Mode::Asked).unwrap(), Outcome::Newest("adrenalin 0.2.0".into()));
    assert_eq!(run(&good, "0.3.0-canary.1", false, Mode::Asked).unwrap(), Outcome::Newest("adrenalin 0.3.0-canary.1".into()));
    assert_eq!(run(&good, "0.3.0-canary.1", true, Mode::Check).unwrap(), Outcome::Available("adrenalin 0.2.0".into()));
    assert!(run(&program_release(&pair(2), "0.2.0", b"new", b"new"), "0.1.0", false, Mode::Asked).is_err());
    assert!(run(&program_release(&s.key, "0.2.0", b"new", b"bad"), "0.1.0", false, Mode::Asked).is_err());
    assert!(run(&good, "0.1.0", false, Mode::Asked).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"old");
    assert_eq!(std::fs::read_dir(&s.dir).unwrap().count(), 1);
}
