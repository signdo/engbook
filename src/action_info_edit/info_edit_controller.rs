use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
};

use crate::{
    App,
    action::Controller,
    action_info_edit::{info_edit_model::InfoEditModel, info_edit_view::InfoEditView},
};

#[derive(Default, Debug)]
pub struct InfoEditController {
    model: InfoEditModel,
    view: InfoEditView,
}

impl Controller for InfoEditController {
    fn run(&mut self, terminal: &mut DefaultTerminal, app: &mut App) -> std::io::Result<()> {
        terminal.draw(|frame| self.view.draw(frame))?;
        self.handle_events(app)?;
        Ok(())
    }
}

impl InfoEditController {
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
