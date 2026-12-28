use crate::model::Model;
use crate::pack::{pack, unpack};
use crate::scan::analyse::{read, Read};
use crate::scan::judge;
use crate::wanted::wanted;
use anyhow::{ensure, Context, Result};

#[derive(Default)]
pub struct Session {
    model: Option<Model>,
    found: Vec<(String, Option<Read>)>,
}

impl Session {
    fn model(&self) -> Result<&Model> {
        self.model.as_ref().context("no model yet")
    }

    pub fn load(&mut self, raw: &[u8]) -> Result<Vec<u8>> {
        self.model = Some(Model::load(raw)?);
        Ok(Vec::new())
    }

    pub fn wanted(&self, paths: &[u8]) -> Result<Vec<u8>> {
        let paths: Vec<&str> = serde_json::from_slice(paths)?;
        Ok(serde_json::to_vec(&paths.iter().map(|p| wanted(p)).collect::<Vec<_>>())?)
    }

    pub fn read(&self, source: &[u8]) -> Result<Vec<u8>> {
        Ok(read(self.model()?, source).map_or(Vec::new(), |r| pack(&r)))
    }

    pub fn add(&mut self, path: &[u8], packed: &[u8]) -> Result<Vec<u8>> {
        let read = if packed.is_empty() { None } else { Some(unpack(packed)?) };
        let states = self.model()?.states.len();
        ensure!(read.as_ref().is_none_or(|r| r.1.evidence.c == states), "read by another model");
        self.found.push((String::from_utf8_lossy(path).into_owned(), read));
        Ok(Vec::new())
    }

    pub fn judge(&mut self, root: &[u8]) -> Result<Vec<u8>> {
        let mut found = std::mem::take(&mut self.found);
        found.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(serde_json::to_vec(&judge(self.model()?, String::from_utf8_lossy(root).into_owned(), found, true))?)
    }
}
