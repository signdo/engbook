use std::{cell::RefCell, path::PathBuf};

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
    content_chars: RefCell<Vec<char>>,
    content_index: RefCell<usize>,

    eng_struct: &'a EngStruct,
    file_path: &'a PathBuf,
}

impl<'a> PlayPunch<'a> {
    pub fn new(eng_struct: &'a EngStruct, file_path: &'a PathBuf) -> Self {
        Self {
            input: RefCell::default(),
            content_index: RefCell::default(),
            content_chars: if let Some(content) = eng_struct.article.contents().get(0) {
                RefCell::new(content.chars().collect())
            } else {
                RefCell::default()
            },
            eng_struct,
            file_path,
        }
    }

    fn set_previous_content(&self) {
        let index = *self.content_index.borrow();
        if *self.content_index.borrow() > 0 {
            *self.content_index.borrow_mut() = index.saturating_sub(1);
            *self.content_chars.borrow_mut() = if let Some(content) = self
                .eng_struct
                .article
                .contents()
                .get(index.saturating_sub(1))
            {
                content.chars().collect()
            } else {
                Vec::default()
            };
            self.input.borrow_mut().clear();
        }
    }

    fn set_next_content(&self) {
        let index = *self.content_index.borrow();
        if index < self.eng_struct.article.line_count().saturating_sub(1) {
            *self.content_index.borrow_mut() = index.saturating_add(1);
            *self.content_chars.borrow_mut() = if let Some(content) = self
                .eng_struct
                .article
                .contents()
                .get(index.saturating_add(1))
            {
                content.chars().collect()
            } else {
                Vec::default()
            };
            self.input.borrow_mut().clear();
        }
    }
}

impl<'a> Controller for PlayPunch<'a> {
    fn run(&self, terminal: &mut DefaultTerminal, app: &mut App) -> std::io::Result<()> {
        terminal.draw(|frame| frame.render_widget(self, frame.area()))?;

        let left_event = || {
            let _ = self.input.borrow_mut().pop();
        };
        let right_event = || {
            if self
                .input
                .borrow()
                .len()
                .lt(&self.content_chars.borrow().len())
            {
                let input_len = self.input.borrow().len();
                self.input
                    .borrow_mut()
                    .push(self.content_chars.borrow()[input_len]);
            }
            if self
                .input
                .borrow()
                .len()
                .ge(&self.content_chars.borrow().len())
            {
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
                        if self
                            .input
                            .borrow()
                            .len()
                            .lt(&self.content_chars.borrow().len())
                        {
                            self.input.borrow_mut().push(ch);
                        }
                        if self
                            .input
                            .borrow()
                            .len()
                            .ge(&self.content_chars.borrow().len())
                            && self.input.borrow().eq(&(*self.content_chars.borrow()))
                        {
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
                self.eng_struct
                    .article
                    .contents()
                    .get(self.content_index.borrow().saturating_sub(1))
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

        // Middle paragraph
        let mut index = 0;
        let mut build_line = Line::default();
        let content_chars = self.content_chars.borrow().to_owned();

        while index < self.content_chars.borrow().len() {
            if let Some(ch) = content_chars.get(index) {
                if let Some(ch_input) = self.input.borrow().get(index) {
                    build_line.push_span(if ch.eq(ch_input) {
                        ch.green().bold()
                    } else {
                        ch.on_red()
                    });
                    index += 1;
                } else {
                    build_line.push_span(ch.to_span());
                    index += 1;
                }
            } else {
                break;
            }
        }

        // set style for cursor position
        if let Some(span) = build_line.spans.get_mut(self.input.borrow().len()) {
            span.style = span.style.on_light_cyan();
        }

        Paragraph::new(Text::from(build_line).left_aligned())
            .block(Block::new().padding(Padding::symmetric(2, 0)))
            .wrap(Wrap { trim: true })
            .render(middle_area, buf);

        Paragraph::new(
            Text::from(
                if self.content_index.borrow().lt(&self
                    .eng_struct
                    .article
                    .line_count()
                    .saturating_sub(1))
                {
                    self.eng_struct
                        .article
                        .contents()
                        .get(self.content_index.borrow().saturating_add(1))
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
