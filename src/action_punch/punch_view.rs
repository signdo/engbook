use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Stylize,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};

#[derive(Default, Debug)]
pub struct PunchView;

impl Widget for &PunchView {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let [left_area, right_area] =
            Layout::horizontal([Constraint::Percentage(35), Constraint::Fill(1)]).areas(area);

        let [info_area, words_area] =
            Layout::vertical([Constraint::Max(6), Constraint::Fill(1)]).areas(left_area);

        Paragraph::new(Text::from(vec!["Line 1".into(), "Line 2".into()]))
            .centered()
            .block(
                Block::bordered()
                    .title(Line::from(" Information "))
                    .title_bottom(Line::from(vec![" Exit: ".into(), "<Esc>".blue()])),
            )
            .render(info_area, buf);
        Paragraph::new(Text::from(vec!["Line 1".into(), "Line 2".into()]))
            .centered()
            .block(
                Block::bordered()
                    .title(Line::from(" Words "))
                    .title_bottom(Line::from(vec![" Exit: ".into(), "<Esc>".blue()])),
            )
            .render(words_area, buf);

        let [top_area, middle_area, bottom_area] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Fill(1),
            Constraint::Fill(1),
        ])
        .areas(right_area);

        Paragraph::new(Text::from(vec!["Line 1".into(), "Line 2".into()]))
            .centered()
            .block(
                Block::bordered()
                    .title(Line::from(" Previous "))
                    .title_bottom(Line::from(vec![" Exit: ".into(), "<Esc>".blue()])),
            )
            .render(top_area, buf);
        Paragraph::new(Text::from(vec!["Line 1".into(), "Line 2".into()]))
            .centered()
            .block(
                Block::bordered()
                    .title(Line::from(" Current "))
                    .title_bottom(Line::from(vec![" Exit: ".into(), "<Esc>".blue()])),
            )
            .render(middle_area, buf);
        Paragraph::new(Text::from(vec!["Line 1".into(), "Line 2".into()]))
            .centered()
            .block(
                Block::bordered()
                    .title(Line::from(" Next "))
                    .title_bottom(Line::from(vec![" Exit: ".into(), "<Esc>".blue()])),
            )
            .render(bottom_area, buf);
    }
}

impl PunchView {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}
