use crate::crypt::Crypt;
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about = "Encrypted KV store")]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand)]
pub enum Cmd {
    Add {
        // If no key is provided in arg, rpassword interactive input
        id: Option<String>,
        #[arg(long, short)]
        key: Option<String>,
    },
    Edit {
        id: Option<String>,
        #[arg(long, short)]
        key: Option<String>,
    },
    Delete {
        id: Option<String>,
        #[arg(long, short)]
        key: Option<String>,
    },
    List {
        #[arg(long, short)]
        verbose: bool,
    },
    Reset,
    Copy {
        id: Option<String>,
        #[arg(long, short)]
        key: Option<String>,
    },
}

pub fn handle_cli(cli: Cli, c: &Crypt) -> Result<()> {
    match cli.cmd {
        Cmd::Add { id, key } => handle_add(c, id, key),
        Cmd::Edit { id, key } => handle_edit(c, id, key),
        Cmd::Delete { id, key } => handle_delete(c, id, key),
        Cmd::List { verbose } => handle_list_entries(verbose),
        Cmd::Reset => handle_reset(),
        Cmd::Copy { id, key } => handle_copy(c, id, key),
    }
}

fn handle_add(c: &Crypt, id: Option<String>, key: Option<String>) -> Result<()> {
    todo!()
}

fn handle_edit(c: &Crypt, id: Option<String>, key: Option<String>) -> Result<()> {
    todo!()
}

fn handle_delete(c: &Crypt, id: Option<String>, key: Option<String>) -> Result<()> {
    todo!()
}

fn handle_list_entries(verbose: bool) -> Result<()> {
    todo!()
}

fn handle_reset() -> Result<()> {
    todo!()
}
fn handle_copy(c: &Crypt, id: Option<String>, key: Option<String>) -> Result<()> {
    todo!()
}
