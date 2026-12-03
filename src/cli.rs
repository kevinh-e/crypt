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
