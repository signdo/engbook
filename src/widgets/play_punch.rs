use std::cell::RefCell;

use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    layout::{Constraint, Layout},
    style::Stylize,
    text::{Line, Text, ToLine, ToSpan},
    widgets::{Block, Borders, Cell, Padding, Paragraph, Row, Table, Widget, Wrap},
};

use crate::{App, eng_struct::EngStruct, widgets::Controller};

#[derive(Debug)]
pub struct PlayPunch<'a> {
    input: RefCell<Vec<char>>,
    content: RefCell<Vec<char>>,
    content_index: RefCell<usize>,

    eng_struct: &'a EngStruct,
    file_name: &'a str,
}

impl<'a> PlayPunch<'a> {
    pub fn new(eng_struct: &'a EngStruct, file_name: &'a str) -> Self {
        Self {
            input: RefCell::default(),
            content_index: RefCell::default(),
            content: RefCell::new(eng_struct.article.get_chars(0).unwrap()),
            eng_struct,
            file_name,
        }
    }

    pub fn content_len(&self) -> usize {
        self.content.borrow().len()
    }

    pub fn input_len(&self) -> usize {
        self.input.borrow().len()
    }

    fn input_push_content_char(&self) {
        if let Some(&ch) = self.content.borrow().get(self.input_len()) {
            self.input.borrow_mut().push(ch);
        }
    }

    fn input_push_char(&self, ch: char) {
        if let Some(_) = self.content.borrow().get(self.input_len()) {
            self.input.borrow_mut().push(ch);
        }
    }

    fn input_eq_content(&self) -> bool {
        self.input.borrow().eq(&(*self.content.borrow()))
    }

    fn input_pop_char(&self) {
        let _ = self.input.borrow_mut().pop();
    }

    fn set_previous_content(&self) {
        let index = *self.content_index.borrow();

        if let Some(content) = self.eng_struct.article.get_prev_chars(index) {
            *self.content_index.borrow_mut() = index.saturating_sub(1);
            *self.content.borrow_mut() = content;
            self.input.borrow_mut().clear();
        }
    }

    fn set_next_content(&self) {
        let index = *self.content_index.borrow();

        if let Some(content) = self.eng_struct.article.get_next_chars(index) {
            *self.content_index.borrow_mut() = index.saturating_add(1);
            *self.content.borrow_mut() = content;
            self.input.borrow_mut().clear();
        }
    }

    fn build_current_line<'b>(&self, content: &'b Vec<char>) -> Line<'b> {
        let mut build_line = Line::default();

        content.iter().enumerate().for_each(|(i, ch)| {
            if let Some(ch_input) = self.input.borrow().get(i) {
                build_line.push_span(if ch.eq(ch_input) {
                    ch.green().bold()
                } else {
                    ch.on_red()
                });
            } else {
                build_line.push_span(ch.to_span());
            }
        });

        if let Some(span) = build_line.spans.get_mut(self.input_len()) {
            span.style = span.style.on_light_cyan().magenta();
        }
        build_line
    }
}

impl<'a> Controller for PlayPunch<'a> {
    fn run(&self, terminal: &mut DefaultTerminal, app: &mut App) -> std::io::Result<()> {
        terminal.draw(|frame| frame.render_widget(self, frame.area()))?;

        let left_event = || {
            self.input_pop_char();
            if (*self.content_index.borrow() != 0) && self.input_len().le(&0) {
                self.set_previous_content();
                for _ in 0..self.content_len() {
                    self.input_push_content_char();
                }
            }
        };

        let right_event = || {
            self.input_push_content_char();
            if self.input_len().ge(&self.content_len()) {
                self.set_next_content();
            }
        };

        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Esc => app.set_exit(),
                    KeyCode::Tab => self.input.borrow_mut().clear(),
                    KeyCode::Right => right_event(),
                    KeyCode::Char('l') if key_event.modifiers.contains(KeyModifiers::CONTROL) => {
                        right_event();
                    }
                    KeyCode::Backspace | KeyCode::Left => left_event(),
                    KeyCode::Char('h') if key_event.modifiers.contains(KeyModifiers::CONTROL) => {
                        left_event();
                    }
                    KeyCode::Up => self.set_previous_content(),
                    KeyCode::Char('p') if key_event.modifiers.contains(KeyModifiers::CONTROL) => {
                        self.set_previous_content();
                    }
                    KeyCode::Down => self.set_next_content(),
                    KeyCode::Char('n') if key_event.modifiers.contains(KeyModifiers::CONTROL) => {
                        self.set_next_content();
                    }
                    KeyCode::Char(ch) => {
                        self.input_push_char(ch);
                        if self.input_eq_content() {
                            self.set_next_content();
                        }
                    }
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
            Layout::vertical([Constraint::Max(7), Constraint::Fill(1)]).areas(left_area);

        Paragraph::new(Text::from(vec![
            Line::from(self.eng_struct.article.title()).cyan(),
            Line::from(vec![
                "Book:    ".into(),
                self.eng_struct.owned_book().to_span(),
            ])
            .left_aligned(),
            Line::from(vec![
                "Author:  ".into(),
                self.eng_struct.article.author().to_span(),
            ])
            .left_aligned(),
            Line::from(vec![
                "Create:  ".into(),
                self.eng_struct.create_date().to_span(),
            ])
            .left_aligned(),
            Line::from(vec![
                "Update:  ".into(),
                self.eng_struct.update_date().to_span(),
            ])
            .left_aligned(),
        ]))
        .centered()
        .block(
            Block::bordered()
                .title_top(Line::from(format!(" {} ", self.file_name.to_span())).left_aligned())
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
            Text::from(
                if let Some(content) = self
                    .eng_struct
                    .article
                    .get_prev(*self.content_index.borrow())
                {
                    if *self.content_index.borrow() != 0 {
                        content.to_owned().green()
                    } else {
                        "".green()
                    }
                } else {
                    "".green()
                },
            )
            .left_aligned(),
        )
        .block(
            Block::new()
                .padding(Padding::new(2, 2, 1, 0))
                .borders(Borders::TOP)
                .title_top(Line::from(vec![
                    " [".to_span(),
                    self.content_index.borrow().saturating_add(1).to_span(),
                    "/".to_span(),
                    self.eng_struct.article.len().to_span(),
                    "] ".to_span(),
                ]))
                .title_top(
                    Line::from(vec![
                        " <Ctrl ".into(),
                        "n:Next, ".into(),
                        "p:Pre, ".into(),
                        "h:Left, ".into(),
                        "l:Right> ".into(),
                    ])
                    .right_aligned(),
                ),
        )
        .wrap(Wrap { trim: true })
        .render(top_area, buf);

        {
            let content = self.content.borrow();
            Paragraph::new(Text::from(self.build_current_line(&content)).left_aligned())
                .block(Block::new().padding(Padding::symmetric(2, 0)))
                .wrap(Wrap { trim: true })
                .render(middle_area, buf);
        }

        Paragraph::new(
            Text::from(
                if let Some(content) = self
                    .eng_struct
                    .article
                    .get_next(*self.content_index.borrow())
                {
                    content.to_owned().magenta()
                } else {
                    "".magenta()
                },
            )
            .left_aligned(),
        )
        .block(
            Block::new()
                .padding(Padding::new(2, 2, 0, 1))
                .borders(Borders::BOTTOM)
                .title_bottom(Line::from(vec![" <Esc:Quit Tab:Clear> ".into()]).left_aligned())
                .title_bottom(
                    Line::from(vec![" <Ctrl ".into(), "A:Add, ".into(), "E:Edit> ".into()])
                        .right_aligned(),
                ),
        )
        .wrap(Wrap { trim: true })
        .render(bottom_area, buf);
    }
}
