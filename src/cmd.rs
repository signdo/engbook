use std::path::PathBuf;

use clap::Parser;

/// Simple program to punch your english book
#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// FILE that you want to play
    #[arg(value_name = "FILE")]
    file_path: PathBuf,
}

impl Args {
    pub fn file_path(&self) -> &PathBuf {
        &self.file_path
    }
}
