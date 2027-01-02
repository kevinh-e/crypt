mod cli;
mod consts;
mod crypt;
mod file;

use clap::Parser;
use cli::{Cli, handle_cli};
use consts::{DEFAULT_DATA_LOCATION, DEFAULT_SAVE_NAME};
use file::repo::{init_save, save_crypt, write_crypt};

use std::fs::{self};
use std::path::PathBuf;

use anyhow::{Context, Result};
use dirs::data_local_dir;

fn main() -> Result<()> {
    let cli = Cli::parse();

    let save_dir: PathBuf = data_local_dir()
        .context("Could not find data directory")?
        .join(DEFAULT_DATA_LOCATION);
    fs::create_dir_all(&save_dir)?;

    let save_path = save_dir.join(DEFAULT_SAVE_NAME);
    let mut c = init_save(&save_path).context("Failed to load saved Crypt")?;
    // immediately save after loading
    write_crypt(&save_path, &c)?;
    save_crypt(&save_path)?;

    handle_cli(cli, &mut c)?;

    println!("{:?}", save_path);
    print!("{:?}", c);

    write_crypt(&save_path, &c)?;
    save_crypt(&save_path)?;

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
