use std::collections::BTreeMap;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

// TODO:
// implement zeroize on vault and entries
// remove debug

#[derive(Serialize, Deserialize, Debug)]
pub struct Crypt {
    entries: BTreeMap<String, Entry>,
}

#[derive(Serialize, Deserialize, Debug, Zeroize)]
pub struct Entry {
    key: String,
    value: String,
    notes: String,
}

impl Crypt {
    pub fn new() -> Crypt {
        Crypt {
            entries: BTreeMap::new(),
        }
    }

    pub fn from_bytes(s: &[u8]) -> Result<Crypt> {
        Ok(serde_json::from_slice(s)?)
    }

    // plain json for debugging until
    // TODO: encryption is implemented
    // - implement a writer and use to_writer with zeroize
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec_pretty(self)?)
    }

    /// Returns:
    ///     - Option<Entry>: the old entry
    pub fn set_entry(
        self,
        id: Option<String>,
        key: Option<String>,
        value: Zeroizing<String>,
    ) -> Result<Option<Zeroizing<Entry>>> {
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
