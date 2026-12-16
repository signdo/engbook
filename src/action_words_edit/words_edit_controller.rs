use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};

use crate::{
    App,
    action::Controller,
    action_words_edit::{words_edit_model::WordsEditModel, words_edit_view::WordsEditView},
};

#[derive(Default, Debug)]
pub struct WordsEditController {
    model: WordsEditModel,
    view: WordsEditView,
}

impl Controller for WordsEditController {
    fn run(
        &mut self,
        terminal: &mut ratatui::DefaultTerminal,
        app: &mut crate::App,
    ) -> std::io::Result<()> {
        terminal.draw(|frame| self.view.draw(frame))?;
        self.handle_events(app)?;
        Ok(())
    }
}

impl WordsEditController {
    pub fn new() -> Self {
        Self::default()
    }

    fn handle_events(&mut self, app: &mut App) -> std::io::Result<()> {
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
