use crate::crypt::Crypt;

use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

use anyhow::Result;
use zeroize::Zeroizing;

// make the crypt directory if first time using
// read the save file, create if not there
// save after loading to clean up temps and news
// return the object
pub fn init_save(save_path: &Path) -> Result<Crypt> {
    // TODO: file permissions
    if OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(save_path)
        .is_ok()
    {
        return Ok(Crypt::new());
    };

    // try a temp file from previous incomplete save, otherwise load normally
    let temp_savepath: PathBuf = save_path.with_extension("tmp");
    let c = match load_file(&temp_savepath) {
        Ok(c) => c,
        // TODO: assuming permissions are valid for now (error handling when perms fail)
        Err(_) => load_file(save_path)?,
    };

    Ok(c)
}

pub fn load_file(filepath: &Path) -> Result<Crypt> {
    // the buf is already statically sized from read
    let buf = Zeroizing::new(fs::read(filepath)?);
    Crypt::from_bytes(&buf)
}

pub fn write_crypt(filepath: &Path, c: &Crypt) -> Result<()> {
    // TODO: file permissions
    // flush with sync_all
    fs::write(filepath.with_extension("tmp"), c.to_bytes()?)?;

    Ok(())
}

pub fn save_crypt(filepath: &Path) -> Result<()> {
    let temp_filepath: PathBuf = filepath.with_extension("tmp");
    fs::rename(temp_filepath, filepath)?;

    Ok(())
}

pub fn add_entry() {}
pub fn delete_entry() {}
pub fn list_entries() {}
pub fn edit_entry() {}
