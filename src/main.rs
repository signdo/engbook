use std::io;

fn main() -> io::Result<()> {
    ratatui::init();
    ratatui::run(|terminal| engbook::App::new().run(terminal))?;
    ratatui::restore();
    // engbook::App::new().test()?;
    Ok(())
}
