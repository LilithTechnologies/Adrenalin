use anyhow::{ensure, Context, Result};
use ed25519_compact::{PublicKey, Signature};
use serde::de::DeserializeOwned;
use serde::Deserialize;

#[derive(Deserialize)]
struct Envelope {
    body: String,
    signature: String,
}

fn unhex(s: &str) -> Result<Vec<u8>> {
    let s = s.trim().as_bytes();
    ensure!(s.len().is_multiple_of(2), "odd number of hex digits");
    s.chunks(2).map(|c| Ok(u8::from_str_radix(std::str::from_utf8(c)?, 16)?)).collect()
}

pub fn public_key(hex: &str) -> Result<PublicKey> {
    PublicKey::from_slice(&unhex(hex)?).ok().context("this build has a malformed update key")
}

pub fn verify(key: &PublicKey, data: &[u8], signature: &str) -> Result<()> {
    let signature = Signature::from_slice(&unhex(signature)?).ok().context("malformed signature")?;
    ensure!(key.verify(data, &signature).is_ok(), "the signature is wrong: this did not come from the makers of adrenalin");
    Ok(())
}

pub fn open<T: DeserializeOwned>(note: &[u8], key: &PublicKey) -> Result<T> {
    let note: Envelope = serde_json::from_slice(note).context("unreadable release note")?;
    verify(key, note.body.as_bytes(), &note.signature)?;
    Ok(serde_json::from_str(&note.body)?)
}

pub fn plain(file: &str) -> bool {
    !file.starts_with('.') && file.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}
