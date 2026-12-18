use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    ratatui::init();
    ratatui::run(|terminal| engbook::App::new().run(terminal))?;
    ratatui::restore();
    Ok(())
}
