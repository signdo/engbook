use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Stylize,
    text::{Line, Text},
    widgets::{Block, Paragraph},
};

use crate::action_punch::punch_model::Model;

#[derive(Default, Debug)]
pub struct View;

impl View {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn render_main(&self, model: &Model, frame: &mut Frame) {
        let info_paragraph = Paragraph::new(Text::from(vec!["Line 1".into(), "Line 2".into()]))
            .centered()
            .block(
                Block::bordered()
                    .title(Line::from(" Information "))
                    .title_bottom(Line::from(vec![" Exit: ".into(), "<Esc>".blue()])),
            );

        let words_paragraph = Paragraph::new(Text::from(vec!["Line 1".into(), "Line 2".into()]))
            .centered()
            .block(
                Block::bordered()
                    .title(Line::from(" Words "))
                    .title_bottom(Line::from(vec![" Exit: ".into(), "<Esc>".blue()])),
            );

        let paragraph1 = Paragraph::new(Text::from(vec!["Line 1".into(), "Line 2".into()]))
            .centered()
            .block(
                Block::bordered()
                    .title(Line::from(" Previous "))
                    .title_bottom(Line::from(vec![" Exit: ".into(), "<Esc>".blue()])),
            );
        let paragraph2 = Paragraph::new(Text::from(vec!["Line 1".into(), "Line 2".into()]))
            .centered()
            .block(
                Block::bordered()
                    .title(Line::from(" Current "))
                    .title_bottom(Line::from(vec![" Exit: ".into(), "<Esc>".blue()])),
            );
        let paragraph3 = Paragraph::new(Text::from(vec!["Line 1".into(), "Line 2".into()]))
            .centered()
            .block(
                Block::bordered()
                    .title(Line::from(" Next "))
                    .title_bottom(Line::from(vec![" Exit: ".into(), "<Esc>".blue()])),
            );

        let full_layout = Layout::horizontal([Constraint::Percentage(35), Constraint::Fill(1)]);
        let [left_area, right_area] = full_layout.areas(frame.area());

        let left_layout = Layout::vertical([Constraint::Max(6), Constraint::Fill(1)]);
        let [info_area, words_area] = left_layout.areas(left_area);

        let right_layout = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Fill(1),
            Constraint::Fill(1),
        ]);
        let [top_area, middle_area, bottom_area] = right_layout.areas(right_area);

        frame.render_widget(info_paragraph, info_area);
        frame.render_widget(words_paragraph, words_area);
        frame.render_widget(paragraph1, top_area);
        frame.render_widget(paragraph2, middle_area);
        frame.render_widget(paragraph3, bottom_area);
    }
}
