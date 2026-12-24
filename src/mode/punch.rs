use ratatui::{
    Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
};

use crate::{
    eng_struct::EngStruct,
    mode::punch::{edit_word::EditWordController, model::PunchModel, view::PunchView},
};

pub(crate) mod edit_info;
pub(crate) mod edit_paragraph;
pub(crate) mod edit_word;

#[derive(Debug)]
pub struct PunchController<'a> {
    is_running: bool,
    model: PunchModel,
    edit_word: EditWordController<'a>,
}

impl<'a> PunchController<'a> {
    pub fn is_running(&self) -> bool {
        self.is_running
    }

    pub fn set_is_running(&mut self, is_running: bool) {
        self.is_running = is_running
    }

    fn input_push_content_char(&mut self) {
        if let Some(&ch) = self.model.content().get(self.model.input().len()) {
            self.model.input_mut().push(ch);
        }
    }

    fn input_push_char(&mut self, ch: char) {
        if let Some(_) = self.model.content().get(self.model.input().len()) {
            self.model.input_mut().push(ch);
        }
    }

    fn input_eq_content(&self) -> bool {
        self.model.input().eq(self.model.content())
    }

    fn input_pop_char(&mut self) {
        self.model.input_mut().pop();
    }

    fn set_previous_content(&mut self) {
        self.set_pinned_word(true);
        let index = self.model.content_index();

        if let Some(content) = self.model.eng_struct().article.get_prev_chars(index) {
            self.model.set_content_index(index.saturating_sub(1));
            *self.model.content_mut() = content;
            self.model.input_mut().clear();
        }
    }

    fn set_next_content(&mut self) {
        self.set_pinned_word(true);
        let index = self.model.content_index();

        if let Some(content) = self.model.eng_struct().article.get_next_chars(index) {
            self.model.set_content_index(index.saturating_add(1));
            *self.model.content_mut() = content;
            self.model.input_mut().clear();
        }
    }

    fn set_previous_char(&mut self) {
        self.set_pinned_word(true);
        self.input_pop_char();

        if self.model.content_index().ne(&0) && self.model.input().len().le(&0) {
            self.set_previous_content();
            for _ in 0..self.model.content().len() {
                self.input_push_content_char();
            }
        }
    }

    fn set_next_char(&mut self, char: Option<char>) {
        self.set_pinned_word(true);

        if let Some(ch) = char {
            self.input_push_char(ch);
            if self.input_eq_content() {
                self.set_next_content();
            }
        } else {
            self.input_push_content_char();
            if self.model.input().len().ge(&self.model.content().len()) {
                self.set_next_content();
            }
        }
    }

    fn pinned_word(&mut self) -> Option<String> {
        if let Some(pinned_word) = self.model.pinned_word() {
            Some(
                self.model.content()[pinned_word.0..=pinned_word.1]
                    .iter()
                    .collect(),
            )
        } else {
            None
        }
    }

    fn set_pinned_word(&mut self, clear: bool) {
        if clear {
            self.model.set_pinned_word(None);
            return;
        }

        let index = self.model.input().len();
        let content = self.model.content();

        if let Some(ch) = content.get(index) {
            if !ch.is_alphabetic() {
                self.model.set_pinned_word(None);
                return;
            }
        } else {
            self.model.set_pinned_word(None);
            return;
        }

        let mut start_index = index;
        while start_index.ne(&0) {
            let tmp = start_index.saturating_sub(1);
            if let Some(ch) = content.get(tmp) {
                if !ch.is_alphabetic() {
                    break;
                } else {
                    start_index = tmp;
                }
            } else {
                break;
            }
        }

        let mut end_index = index;
        while end_index.ne(&content.len().saturating_sub(1)) {
            let tmp = end_index.saturating_add(1);
            if let Some(ch) = content.get(tmp) {
                if !ch.is_alphabetic() {
                    break;
                } else {
                    end_index = tmp;
                }
            } else {
                break;
            }
        }

        if start_index.eq(&end_index) {
            self.model.set_pinned_word(None);
        } else {
            self.model.set_pinned_word(Some((start_index, end_index)));
        }
    }
    pub fn new(eng_struct: &EngStruct, file_name: &str) -> Self {
        Self {
            is_running: bool::default(),
            model: PunchModel::new(eng_struct, file_name),
            edit_word: EditWordController::new(),
        }
    }

    pub fn handle_event(&mut self) -> std::io::Result<()> {
        if self.edit_word.is_running() {
            self.edit_word.handle_event()?;
        } else {
            match event::read()? {
                Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                    match key_event.code {
                        KeyCode::Esc => self.set_is_running(false),
                        KeyCode::Tab => {
                            self.set_pinned_word(true);
                            self.model.input_mut().clear();
                        }
                        KeyCode::Right => self.set_next_char(None),
                        KeyCode::Char('l')
                            if key_event.modifiers.contains(KeyModifiers::CONTROL) =>
                        {
                            self.set_next_char(None);
                        }
                        KeyCode::Backspace | KeyCode::Left => self.set_previous_char(),
                        KeyCode::Char('h')
                            if key_event.modifiers.contains(KeyModifiers::CONTROL) =>
                        {
                            self.set_previous_char();
                        }
                        KeyCode::Up => self.set_previous_content(),
                        KeyCode::Char('k')
                            if key_event.modifiers.contains(KeyModifiers::CONTROL) =>
                        {
                            self.set_previous_content();
                        }
                        KeyCode::Down => self.set_next_content(),
                        KeyCode::Char('j')
                            if key_event.modifiers.contains(KeyModifiers::CONTROL) =>
                        {
                            self.set_next_content();
                        }
                        KeyCode::Char('a')
                            if key_event.modifiers.contains(KeyModifiers::CONTROL) =>
                        {
                            if self.model.pinned_word().is_some() {
                                self.set_pinned_word(true);
                            } else {
                                self.set_pinned_word(false);
                                if let Some(eng) = &self.pinned_word() {
                                    self.edit_word.set_is_running(true);
                                    self.edit_word.set_eng(eng);
                                }
                            }
                        }
                        KeyCode::Char(ch) => {
                            self.set_next_char(Some(ch));
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn draw(&self, frame: &mut Frame) {
        frame.render_widget(
            &PunchView::new(
                &self.model.eng_struct(),
                &self.model.content(),
                self.model.content_index(),
                &self.model.file_name(),
                &self.model.input(),
                &self.model.pinned_word(),
            ),
            frame.area(),
        );
        if self.edit_word.is_running() {
            self.edit_word.draw(frame);
        }
    }
}

mod model {
    use crate::eng_struct::EngStruct;

    #[derive(Debug, Default)]
    pub struct PunchModel {
        input: Vec<char>,
        content: Vec<char>,
        content_index: usize,
        pinned_word: Option<(usize, usize)>,
        eng_struct: EngStruct,
        file_name: String,
    }

    impl PunchModel {
        pub fn file_name(&self) -> &str {
            &self.file_name
        }

        pub fn eng_struct_mut(&mut self) -> &mut EngStruct {
            &mut self.eng_struct
        }

        pub fn eng_struct(&self) -> &EngStruct {
            &self.eng_struct
        }

        pub fn pinned_word(&self) -> Option<(usize, usize)> {
            self.pinned_word
        }

        pub fn set_pinned_word(&mut self, pinned_word: Option<(usize, usize)>) {
            self.pinned_word = pinned_word
        }

        pub fn content_index(&self) -> usize {
            self.content_index
        }

        pub fn set_content_index(&mut self, content_index: usize) {
            self.content_index = content_index
        }

        pub fn content(&self) -> &Vec<char> {
            &self.content
        }

        pub fn content_mut(&mut self) -> &mut Vec<char> {
            &mut self.content
        }

        pub fn input(&self) -> &Vec<char> {
            &self.input
        }

        pub fn input_mut(&mut self) -> &mut Vec<char> {
            &mut self.input
        }

        pub fn new(eng_struct: &EngStruct, file_name: &str) -> Self {
            Self {
                input: Vec::default(),
                content: if let Some(content) = eng_struct.article.get_chars(0) {
                    content
                } else {
                    Vec::default()
                },
                content_index: usize::default(),
                pinned_word: Option::default(),
                eng_struct: eng_struct.to_owned(),
                file_name: file_name.to_owned(),
            }
        }
    }
}

mod view {
    use ratatui::{
        layout::{Constraint, Layout},
        style::Stylize,
        text::{Line, Text, ToLine, ToSpan},
        widgets::{Block, Borders, Cell, Padding, Paragraph, Row, Table, Widget, Wrap},
    };

    use crate::eng_struct::EngStruct;

    #[derive(Debug)]
    pub struct PunchView<'a> {
        eng_struct: &'a EngStruct,
        content: &'a Vec<char>,
        content_index: usize,
        file_name: &'a str,
        input: &'a Vec<char>,
        pinned_word: &'a Option<(usize, usize)>,
    }

    impl<'a> PunchView<'a> {
        pub fn new(
            eng_struct: &'a EngStruct,
            content: &'a Vec<char>,
            content_index: usize,
            file_name: &'a str,
            input: &'a Vec<char>,
            pinned_word: &'a Option<(usize, usize)>,
        ) -> Self {
            Self {
                eng_struct,
                content,
                content_index,
                file_name,
                input,
                pinned_word,
            }
        }
        fn build_current_line(&self) -> Line<'a> {
            let mut build_line = Line::default();

            self.content.iter().enumerate().for_each(|(i, ch)| {
                let mut is_pinned_word = false;
                if let Some(word_index) = self.pinned_word {
                    if i.ge(&word_index.0) && i.le(&word_index.1) {
                        is_pinned_word = true;
                    }
                }

                if let Some(ch_input) = self.input.get(i) {
                    let mut span = if ch.eq(ch_input) {
                        ch.green().bold()
                    } else {
                        ch.on_red()
                    };
                    if is_pinned_word {
                        span = span.underlined()
                    }
                    build_line.push_span(span);
                } else {
                    build_line.push_span(if is_pinned_word {
                        ch.underlined()
                    } else {
                        ch.to_span()
                    });
                }
            });

            if let Some(span) = build_line.spans.get_mut(self.input.len()) {
                span.style = span.style.on_light_cyan().magenta();
            }
            build_line
        }
    }

    impl<'a> Widget for &PunchView<'a> {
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
                    if let Some(content) = self.eng_struct.article.get_prev(self.content_index) {
                        if self.content_index != 0 {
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
                        self.content_index.saturating_add(1).to_span(),
                        "/".to_span(),
                        self.eng_struct.article.len().to_span(),
                        "] ".to_span(),
                    ]))
                    .title_top(
                        Line::from(vec![
                            " <Ctrl ".into(),
                            "j:Next, ".into(),
                            "k:Prev, ".into(),
                            "h:Left, ".into(),
                            "l:Right> ".into(),
                        ])
                        .right_aligned(),
                    ),
            )
            .wrap(Wrap { trim: true })
            .render(top_area, buf);

            Paragraph::new(Text::from(self.build_current_line()).left_aligned())
                .block(Block::new().padding(Padding::symmetric(2, 0)))
                .wrap(Wrap { trim: true })
                .render(middle_area, buf);

            Paragraph::new(
                Text::from(
                    if let Some(content) = self.eng_struct.article.get_next(self.content_index) {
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
                        Line::from(vec![" <Ctrl ".into(), "a:Add, ".into(), "e:Edit> ".into()])
                            .right_aligned(),
                    ),
            )
            .wrap(Wrap { trim: true })
            .render(bottom_area, buf);
        }
    }
}
