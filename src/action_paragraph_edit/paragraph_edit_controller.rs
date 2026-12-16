use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};

use crate::{
    App,
    action::Controller,
    action_paragraph_edit::{
        paragraph_edit_model::ParagraphEditModel, paragraph_edit_view::ParagraphEditView,
    },
};

#[derive(Default, Debug)]
pub struct ParagraphEditController {
    model: ParagraphEditModel,
    view: ParagraphEditView,
}

impl Controller for ParagraphEditController {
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

impl ParagraphEditController {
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
