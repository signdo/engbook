use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
};

pub(crate) mod punch;

#[derive(Debug, Default)]
pub enum AppMode {
    #[default]
    NoUI,
    Punch,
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

pub trait Controller {
    type Item;

    fn is_running(&self) -> bool;
    fn set_is_running(&mut self, is_running: bool);
    fn handle_event(&mut self) -> std::io::Result<Self::Item>;
    fn draw(&self, frame: &mut Frame);
}
