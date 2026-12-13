use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Constraint, Layout},
    style::Stylize,
    text::{Line, Text},
    widgets::{Block, Paragraph},
};

pub(crate) mod eng_file;
pub(crate) mod eng_struct;
pub(crate) mod eng_widgets;
pub(crate) mod ui;

#[derive(Default, Debug)]
pub struct App {
    exit: bool,
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn exit(&mut self) {
        self.exit = true;
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        match event::read()? {
            Event::Key(key_evnet) if key_evnet.kind == KeyEventKind::Press => {
                match key_evnet.code {
                    KeyCode::Esc => self.exit(),
                    KeyCode::Char(_) => {}
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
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
