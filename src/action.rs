use std::io::Result;

use ratatui::DefaultTerminal;

use crate::App;

#[derive(PartialEq, Default, Debug)]
pub enum ActionMode {
    #[default]
    PunchMode,
    InfoEditMode,
    WordsEditMode,
    ParagraphEditMode,
}

pub trait Controller {
    fn run(&mut self, terminal: &mut DefaultTerminal, app: &mut App) -> Result<()>;
}
