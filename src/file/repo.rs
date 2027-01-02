use super::consts::{FILE_VERSION, MAGIC, TEMP_FILE_EXTENSION};
use crate::crypt::Crypt;

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::Result;
use zeroize::Zeroizing;

// make the crypt directory if first time using
// read the save file, create if not there
// save after loading to clean up temps and news
// return the object
pub fn init_save(save_path: &Path) -> Result<Crypt> {
    // TODO: file permissions
    if let Ok(f) = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(save_path)
    {
        return new_save(f);
    };

    // try a temp file from previous incomplete save, otherwise load normally
    let temp_savepath: PathBuf = save_path.with_extension(TEMP_FILE_EXTENSION);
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

// TODO: encrypted version
pub fn write_crypt(filepath: &Path, c: &Crypt) -> Result<()> {
    // TODO: file permissions
    // flush with sync_all
    fs::write(filepath.with_extension(TEMP_FILE_EXTENSION), c.to_bytes()?)?;

    Ok(())
}

pub fn save_crypt(filepath: &Path) -> Result<()> {
    let temp_filepath: PathBuf = filepath.with_extension(TEMP_FILE_EXTENSION);
    fs::rename(temp_filepath, filepath)?;

    Ok(())
}

pub fn new_save(mut f: File) -> Result<Crypt> {
    write_header(&mut f)?;

    let pass = Zeroizing::new(rpassword::prompt_password(
        "Set the password for your crypt:",
    )?);

    Ok(Crypt::new())
}

fn write_header(f: &mut File) -> Result<()> {
    f.write_all(&MAGIC);
    f.write_all(&FILE_VERSION);
    f.write_all()
}

// NOTE: how to build an encrypted save file with a header
//
// File layout:
// # --- HEADER ---
// [ magic number ]
// [ version ]
// [ slot count ]
// --- KEK SLOTS ---
// [ key type ]
// [ argon2: version + variant (2id) ]
// [ argon2: m_cost ]
// [ argon2: t_cost ]
// [ argon2: p_cost ]
// [ argon2: salt ]
// [ wrapped DEK nonce ]
// [ wrapped DEK + tag ]
// --- DATA ---
// [ cyphertext nonce ]
// [ cyphertext + tag ]
//
// Version reference:
// --- v1 ---
// argon2id: RFC 9106 s.4
// XChaCha20-Poly1305
//
// Steps to build:
// - build header method
// - set password on first launch
// - encrypt Crypt
// - write whole file
// - validation
// - change password/ add password
