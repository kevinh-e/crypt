use std::collections::BTreeMap;
use std::io::{self, Write};

use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use zeroize::{ZeroizeOnDrop, Zeroizing};

// TODO:
// remove debug

#[derive(Serialize, Deserialize, Debug)]
pub struct Crypt {
    entries: BTreeMap<String, Entry>,
    iter: usize,
}

impl Crypt {
    pub fn new() -> Crypt {
        Crypt {
            entries: BTreeMap::new(),
            iter: 0,
        }
    }

    pub fn from_bytes(s: &[u8]) -> Result<Crypt> {
        Ok(serde_json::from_slice(s)?)
    }

    // plain json for debugging until
    // TODO: encryption is implemented
    // - implement a writer and use to_writer with zeroize
    pub fn to_bytes(&self) -> Result<Zeroizing<Vec<u8>>> {
        // Measure the size of the crypt to statically size the output vec
        let mut measure = LenMeasure::new();
        serde_json::to_writer_pretty(&mut measure, self)?;

        let mut ret = Zeroizing::new(Vec::with_capacity(measure.size));
        serde_json::to_writer_pretty(&mut *ret, self)?;
        Ok(ret)
    }

    /// use the iter value for id and iterate
    pub fn default_id(&mut self) -> String {
        while self.entries.contains_key(&self.iter.to_string()) {
            self.iter += 1;
        }
        (self.iter).to_string()
    }

    pub fn add_entry(&mut self, id: Option<String>, entry: Entry) -> Result<()> {
        let entry_id = id.unwrap_or_else(|| self.default_id());
        ensure!(
            !self.entries.contains_key(&entry_id),
            "Entry already exists with the same id {}",
            &entry_id
        );
        self.entries.insert(entry_id, entry);

        Ok(())
    }

    /// Returns:
    ///     - Option<Entry>: the old entry
    pub fn set_entry(self, entry: Entry) -> Result<Option<Entry>> {
        todo!()
    }

    pub fn delete_entry() -> Result<()> {
        todo!()
    }

    pub fn list_entries() -> Result<Vec<Entry>> {
        todo!()
    }

    pub fn reset_crypt() -> Result<()> {
        todo!()
    }

    pub fn copy_entry() -> Result<()> {
        todo!()
    }
}

#[derive(Serialize, Deserialize, Debug, ZeroizeOnDrop)]
pub struct Entry {
    key: Option<String>,
    value: Option<String>,
    notes: Option<String>,
}

impl Entry {
    pub fn new(key: Option<String>, value: Option<String>, notes: Option<String>) -> Entry {
        Entry { key, value, notes }
    }
}

struct LenMeasure {
    pub size: usize,
}

impl LenMeasure {
    fn new() -> LenMeasure {
        LenMeasure { size: 0 }
    }
}

impl Write for LenMeasure {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.size += buf.len();
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
