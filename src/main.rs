mod crypt;
use crypt::Crypt;

use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use dirs::data_local_dir;
use zeroize::Zeroizing;

const DEFAULT_DATA_LOCATION: &str = "crypt";
const DEFAULT_SAVE_NAME: &str = "save";

fn main() -> Result<()> {
    let save_dir: PathBuf = data_local_dir()
        .context("Could not find data directory")?
        .join(DEFAULT_DATA_LOCATION);
    fs::create_dir_all(&save_dir)?;

    let save_path = save_dir.join(DEFAULT_SAVE_NAME);
    let c = init_save(&save_path).context("Failed to load saved Crypt")?;
    // immediately save after loading
    write_crypt(&save_path, &c)?;
    save_crypt(&save_path)?;

    print!("{:?}", save_path);
    print!("{:?}", c);

    Ok(())
}

// make the crypt directory if first time using
// read the save file, create if not there
// save after loading to clean up temps and news
// return the object
fn init_save(save_path: &Path) -> Result<Crypt> {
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

fn load_file(filepath: &Path) -> Result<Crypt> {
    // the buf is already statically sized from read
    let buf = Zeroizing::new(fs::read(filepath)?);
    Crypt::from_bytes(&buf)
}

fn write_crypt(filepath: &Path, c: &Crypt) -> Result<()> {
    // TODO: file permissions
    fs::write(filepath.with_extension("tmp"), c.to_bytes()?)?;

    Ok(())
}

fn save_crypt(filepath: &Path) -> Result<()> {
    let temp_filepath: PathBuf = filepath.with_extension("tmp");
    fs::rename(temp_filepath, filepath)?;

    Ok(())
}

// TODO: list:
// create vault objects (in memory)
// create a persistent file if it desn't exist (start with plaintext)
// open persistent file
// loading and saving from that file into memory as vault objects
// performance profiling
// cli args for crud
// encryption
// ui
// touchid
