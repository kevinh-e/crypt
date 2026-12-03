mod cli;
mod consts;
mod crypt;
mod repo;

use cli::Cli;
use consts::{DEFAULT_DATA_LOCATION, DEFAULT_SAVE_NAME};
use crypt::Crypt;
use repo::{init_save, save_crypt, write_crypt};

use std::fs::{self};
use std::path::PathBuf;

use anyhow::{Context, Result};
use dirs::data_local_dir;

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

    handle_args(refs, &c);

    Ok(())
}

fn handle_args(refs: Vec<&str>, c: &Crypt) -> Result<()> {
    match refs.as_slice() {
        ["add", item] => add_entry(),
        ["delete", item] => delete_entry(),
        ["list"] => list_entries(),
        ["edit", item, edit] => edit_entry(),
        _ => help(),
    }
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
