use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    widgets::Widget,
};

use crate::widgets::Controller;

#[derive(Default, Debug)]
pub struct EditParagraph;

impl EditParagraph {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Controller for EditParagraph {
    fn run(
        &self,
        terminal: &mut ratatui::DefaultTerminal,
        app: &mut crate::App,
    ) -> std::io::Result<()> {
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

impl Widget for &EditParagraph {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        todo!()
    }
}
