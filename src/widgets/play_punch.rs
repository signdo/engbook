use std::{cell::RefCell, path::PathBuf};

use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Constraint, Layout},
    style::Stylize,
    text::{Line, Text, ToLine, ToSpan},
    widgets::{Block, Borders, Cell, Padding, Paragraph, Row, Table, Widget},
};

use crate::{App, eng_struct::EngStruct, widgets::Controller};

#[derive(Debug)]
pub struct PlayPunch<'a> {
    content_index: RefCell<usize>,
    content_char_index: RefCell<usize>,
    error_char_index_list: RefCell<Vec<usize>>,
    eng_struct: &'a EngStruct,
    file_path: &'a PathBuf,
}

impl<'a> PlayPunch<'a> {
    pub fn new(eng_struct: &'a EngStruct, file_path: &'a PathBuf) -> Self {
        Self {
            content_index: RefCell::default(),
            content_char_index: RefCell::default(),
            error_char_index_list: RefCell::default(),
            eng_struct,
            file_path,
        }
    }

    fn content(&self, index: usize) -> Option<&String> {
        self.eng_struct.article.contents().get(index)
    }

    fn content_chars(&self) -> Vec<char> {
        if let Some(content) = self.content(*self.content_char_index.borrow()) {
            content.chars().collect::<Vec<char>>()
        } else {
            Vec::new()
        }
    }

    fn content_len(&self) -> usize {
        if let Some(content) = self.content(*self.content_index.borrow()) {
            content.len()
        } else {
            0
        }
    }

    fn contents_len(&self) -> usize {
        self.eng_struct.article.line_count()
    }

    fn set_previous_content_char(&self) {
        let index = self.content_char_index.borrow().saturating_sub(1);
        if let Some(_) = self.content_chars().get(index) {
            if let Some(&val) = self.error_char_index_list.borrow().last() {
                if val == index {
                    let _ = self.error_char_index_list.borrow_mut().pop();
                }
            }
            *self.content_char_index.borrow_mut() = index.saturating_sub(1);
        }
    }

    fn set_next_content_char(&self, ch: char) {
        let index = self.content_char_index.borrow().saturating_add(1);
        if let Some(c) = self.content_chars().get(index) {
            if c.ne(&ch) {
                self.error_char_index_list.borrow_mut().push(index);
            }
            *self.content_char_index.borrow_mut() = index.saturating_add(1);
        }
    }

    fn set_previous_content(&self) {
        let index = *self.content_index.borrow();
        if *self.content_index.borrow() > 0 {
            *self.content_index.borrow_mut() = index.saturating_sub(1);
            *self.content_char_index.borrow_mut() = usize::default();
        }
    }

    fn set_next_content(&self) {
        let index = *self.content_index.borrow();
        if index < self.contents_len().saturating_sub(1) {
            *self.content_index.borrow_mut() = index.saturating_add(1);
            *self.content_char_index.borrow_mut() = usize::default();
        }
    }
}

impl<'a> Controller for PlayPunch<'a> {
    fn run(&self, terminal: &mut DefaultTerminal, app: &mut App) -> std::io::Result<()> {
        terminal.draw(|frame| frame.render_widget(self, frame.area()))?;

        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Esc => app.set_exit(),
                    KeyCode::Char(ch) => {
                        self.set_next_content_char(ch);
                        if self.content_char_index.borrow().eq(&self.content_len()) {
                            self.set_next_content();
                        }
                    }
                    KeyCode::Right => {
                        *self.content_char_index.borrow_mut() =
                            self.content_char_index.borrow().saturating_add(1);
                        if self.content_char_index.borrow().eq(&self.content_len()) {
                            self.set_next_content();
                        }
                    }
                    KeyCode::Backspace | KeyCode::Left => {
                        self.set_previous_content_char();
                    }
                    KeyCode::Up => self.set_previous_content(),
                    KeyCode::Down => self.set_next_content(),
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl<'a> Widget for &PlayPunch<'a> {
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
            Line::from(vec!["Book:    ".into(), self.eng_struct.book_name().into()]).left_aligned(),
            Line::from(vec![
                "Create:  ".into(),
                self.eng_struct.create_datetime().to_span(),
            ])
            .left_aligned(),
            Line::from(vec![
                "Update:  ".into(),
                self.eng_struct.update_datetime().to_span(),
            ])
            .left_aligned(),
        ]))
        .centered()
        .block(
            Block::bordered()
                .title_top(
                    Line::from(self.file_path.file_name().map_or(" ??? ".to_string(), |s| {
                        format!(" {} ", s.to_string_lossy().to_string())
                    }))
                    .left_aligned(),
                )
                .padding(Padding::symmetric(1, 0)),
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
        .block(
            Block::bordered()
                .title_top("Raw Words")
                .padding(Padding::symmetric(1, 1)),
        )
        .render(words_area, buf);

        let [top_area, middle_area, bottom_area] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Fill(1),
            Constraint::Fill(1),
        ])
        .areas(right_area);

        Paragraph::new(
            Text::from(if self.content_index.borrow().eq(&0) {
                "".to_span().green()
            } else {
                self.content(self.content_index.borrow().saturating_sub(1))
                    .unwrap()
                    .to_span()
                    .green()
            })
            .left_aligned(),
        )
        .block(
            Block::new()
                .padding(Padding::new(2, 2, 1, 0))
                .borders(Borders::TOP)
                .title_top(Line::from(vec![
                    " [".to_span(),
                    (if self.eng_struct.article.line_count() > 0 {
                        self.content_index.borrow().saturating_add(1)
                    } else {
                        0
                    })
                    .to_span(),
                    "/".to_span(),
                    self.eng_struct.article.line_count().to_span(),
                    "] ".to_span(),
                ]))
                .title_top(
                    Line::from(vec![
                        " <Ctrl ".into(),
                        "C:Clear, ".into(),
                        "J:Next, ".into(),
                        "K:Pre, ".into(),
                        "H:Left, ".into(),
                        "L:Right> ".into(),
                    ])
                    .right_aligned(),
                ),
        )
        .render(top_area, buf);

        Paragraph::new(
            Text::from(
                self.content(*self.content_index.borrow())
                    .unwrap_or(&"".to_string())
                    .to_span(),
            )
            .left_aligned(),
        )
        .block(Block::new().padding(Padding::symmetric(2, 0)))
        .render(middle_area, buf);

        Paragraph::new(
            Text::from(
                if self
                    .content_index
                    .borrow()
                    .lt(&self.contents_len().saturating_sub(1))
                {
                    self.content(self.content_index.borrow().saturating_add(1))
                        .unwrap()
                        .to_span()
                        .magenta()
                } else {
                    "".to_span().magenta()
                },
            )
            .left_aligned(),
        )
        .block(
            Block::new()
                .padding(Padding::new(2, 2, 0, 1))
                .borders(Borders::BOTTOM)
                .title_bottom(Line::from(vec![" <Esc:Quit> ".into()]).left_aligned())
                .title_bottom(
                    Line::from(vec![" <Ctrl ".into(), "A:Add, ".into(), "E:Edit> ".into()])
                        .right_aligned(),
                ),
        )
        .render(bottom_area, buf);
    }
}
