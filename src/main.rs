use std::error::Error;

mod cmd;
use clap::Parser;

use crate::cmd::Cli;

fn main() -> Result<(), Box<dyn Error>> {
    let args = Cli::parse();

    ratatui::init();
    ratatui::run(|terminal| engbook::App::new().run(terminal, &args.from_file()))?;
    ratatui::restore();
    Ok(())
}
