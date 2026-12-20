use std::path::PathBuf;

use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};

#[derive(Debug, Subcommand, Serialize, Deserialize)]
pub enum Commands {
    Punch {
        #[arg(id = "ro", short, long)]
        read_only: Option<bool>,
    },

    Words {
        #[arg(id = "ro", short, long)]
        read_only: Option<bool>,
    },

    Convert {
        #[arg(id = "book", short, long, value_name = "NAME")]
        book: Option<String>,

        #[arg(id = "author", short, long, value_name = "NAME")]
        author: Option<String>,

        #[arg(id = "title", short, long, value_name = "TITLE")]
        title: Option<String>,

        #[arg(id = "create-date", short, long, value_name = "YYYY-MM-DD")]
        create_date: Option<String>,

        #[arg(id = "update-date", short, long, value_name = "YYYY-MM-DD")]
        update_date: Option<String>,

        #[arg(id = "output", value_name = "FILE_PATH")]
        output: PathBuf,
    },
}

#[derive(Debug, Parser)]
#[command(version, author, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    #[arg(id = "from", value_name = "FILE_PATH")]
    from: PathBuf,
}

impl Cli {
    pub fn from_file(&self) -> &PathBuf {
        &self.from
    }
}
