use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent},
};

use crate::{
    App,
    action_punch::{punch_model::Model, punch_view::View},
};

#[derive(Debug, Default)]
pub struct Controller {
    model: Model,
    view: View,
}
impl Controller {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn handle_events(&self, app: &mut App, key_event: KeyEvent) -> std::io::Result<()> {
        match key_event.code {
            KeyCode::Esc => app.set_exit(),
            KeyCode::Char(_) => {}
            _ => {}
        }
        Ok(())
    }
    pub fn draw(&self, frame: &mut Frame) {
        self.view.render_main(&self.model, frame);
    }
}
