pub(crate) mod edit_info;
pub(crate) mod edit_paragraph;
pub(crate) mod edit_words;
pub(crate) mod play_punch;

use std::io::Result;

use ratatui::{
    DefaultTerminal,
    layout::{Constraint, Direction, Layout, Rect},
};

use crate::App;

#[derive(Default, Debug)]
pub enum ActionMode {
    #[default]
    NoUIMode,
    PunchMode,
    EditInfoMode,
    EditWordsMode,
    EditParagraphMode,
}

pub trait Controller {
    fn run(&self, terminal: &mut DefaultTerminal, app: &mut App) -> Result<()>;
}

pub fn centered_area(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical_centered_area = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area)[1];
    let centered_area = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical_centered_area)[1];
    centered_area
}
