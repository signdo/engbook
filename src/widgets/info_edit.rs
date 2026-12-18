use ratatui::widgets::Widget;

use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
};

use crate::{App, widgets::Controller};

#[derive(Default, Debug)]
pub struct InfoEdit;

impl InfoEdit {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Controller for InfoEdit {
    fn run(&self, terminal: &mut DefaultTerminal, app: &mut App) -> std::io::Result<()> {
        terminal.draw(|frame| frame.render_widget(self, frame.area()))?;

        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Esc => app.set_exit(),
                    KeyCode::Char(_) => {}
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl Widget for &InfoEdit {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        todo!()
    }
}
