use std::error::Error;

mod cmd;
use clap::Parser;

use crate::cmd::Args;

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    ratatui::init();
    ratatui::run(|terminal| engbook::App::new().run(terminal, args.file_path()))?;
    ratatui::restore();
    Ok(())
}
