use std::{cell::RefCell, path::PathBuf};

use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Constraint, Layout},
    style::Stylize,
    text::{Line, Text, ToLine, ToSpan},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Widget},
};

use crate::{App, eng_struct::EngStruct, widgets::Controller};

#[derive(Debug)]
pub struct Punch<'a> {
    input_char: RefCell<char>,
    content_index: RefCell<usize>,
    inline_char_index: RefCell<usize>,
    error_char_index_list: RefCell<Vec<usize>>,
    eng_struct: &'a EngStruct,
    file_path: &'a PathBuf,
}

impl<'a> Punch<'a> {
    pub fn new(eng_struct: &'a EngStruct, file_path: &'a PathBuf) -> Self {
        Self {
            input_char: RefCell::default(),
            content_index: RefCell::default(),
            inline_char_index: RefCell::default(),
            error_char_index_list: RefCell::default(),
            eng_struct,
            file_path,
        }
    }
}

impl<'a> Controller for Punch<'a> {
    fn run(&self, terminal: &mut DefaultTerminal, app: &mut App) -> std::io::Result<()> {
        terminal.draw(|frame| frame.render_widget(self, frame.area()))?;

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

impl<'a> Widget for &Punch<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let [left_area, right_area] =
            Layout::horizontal([Constraint::Percentage(35), Constraint::Fill(1)]).areas(area);

        let [info_area, words_area] =
            Layout::vertical([Constraint::Max(6), Constraint::Fill(1)]).areas(left_area);

        Paragraph::new(Text::from(vec![
            Line::from(self.eng_struct.article.title()).cyan(),
            Line::from(vec![
                "Book Name: ".into(),
                self.eng_struct.book_name().into(),
            ])
            .left_aligned(),
            Line::from(vec![
                "Create Time: ".into(),
                self.eng_struct.create_datetime().to_span(),
            ])
            .left_aligned(),
            Line::from(vec![
                "Update Time: ".into(),
                self.eng_struct.update_datetime().to_span(),
            ])
            .left_aligned(),
        ]))
        .centered()
        .block(
            Block::bordered().title_top(
                Line::from(self.file_path.file_name().map_or(" ??? ".to_string(), |s| {
                    format!(" {} ", s.to_string_lossy().to_string())
                }))
                .centered(),
            ),
        )
        .render(info_area, buf);

        let rows: Vec<Row> = self
            .eng_struct
            .raw_words
            .words()
            .iter()
            .map(|(k, v)| Row::new(vec![Cell::from(k.to_line()), Cell::from(v.to_line())]))
            .collect();
        Table::new(
            rows,
            [Constraint::Percentage(50), Constraint::Percentage(50)],
        )
        .column_spacing(1)
        .block(Block::bordered().title_top("Raw Words"))
        .render(words_area, buf);

        let [top_area, middle_area, bottom_area] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Fill(1),
            Constraint::Fill(1),
        ])
        .areas(right_area);

        Paragraph::new(
            Text::from(self.eng_struct.article.get_content(0).unwrap().to_span()).left_aligned(),
        )
        .block(Block::new().borders(Borders::TOP).title_top(" Punch "))
        .render(top_area, buf);
        Paragraph::new(
            Text::from(self.eng_struct.article.get_content(1).unwrap().to_span()).left_aligned(),
        )
        .render(middle_area, buf);
        Paragraph::new(
            Text::from(self.eng_struct.article.get_content(2).unwrap().to_span()).left_aligned(),
        )
        .block(
            Block::new()
                .borders(Borders::BOTTOM)
                .title_bottom(Line::from(" Operations ").centered()),
        )
        .render(bottom_area, buf);
    }
}
