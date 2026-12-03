use crate::crypt::{Crypt, Entry};
use anyhow::Result;
use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(version, about = "Encrypted KV store")]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand)]
pub enum Cmd {
    Add(EntryRef),
    Edit(EntryRef),
    Delete(EntryRef),
    List {
        #[arg(long, short)]
        verbose: bool,
    },
    Reset,
    Copy(EntryRef),
}

#[derive(Args)]
pub struct EntryRef {
    id: String,
    // future flags to add
    // #[arg(long, short)]
    // key: Option<String>,
}

pub fn handle_cli(cli: Cli, c: &Crypt) -> Result<()> {
    match cli.cmd {
        Cmd::Add(entry) => handle_add(c, &entry),
        Cmd::Edit(entry) => handle_edit(c, &entry),
        Cmd::Delete(entry) => handle_delete(c, &entry),
        Cmd::List { verbose } => handle_list_entries(verbose),
        Cmd::Reset => handle_reset(),
        Cmd::Copy(entry) => handle_copy(c, &entry),
    }
}

fn handle_add(c: &Crypt, entry: &EntryRef) -> Result<()> {
    todo!()
}

fn handle_edit(c: &Crypt, entry: &EntryRef) -> Result<()> {
    todo!()
}

fn handle_delete(c: &Crypt, entry: &EntryRef) -> Result<()> {
    todo!()
}

fn handle_list_entries(verbose: bool) -> Result<()> {
    todo!()
}

fn handle_reset() -> Result<()> {
    todo!()
}
fn handle_copy(c: &Crypt, entry: &EntryRef) -> Result<()> {
    todo!()
}
