use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
};

use crate::{
    App,
    action::Controller,
    action_punch::{punch_model::PunchModel, punch_view::PunchView},
};

#[derive(Debug, Default)]
pub struct PunchController {
    model: PunchModel,
    view: PunchView,
}

impl Controller for PunchController {
    fn run(&mut self, terminal: &mut DefaultTerminal, app: &mut App) -> std::io::Result<()> {
        terminal.draw(|frame| self.view.draw(frame))?;
        self.handle_events(app)?;
        Ok(())
    }
}

impl PunchController {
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
