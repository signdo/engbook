use ratatui::{
    Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    widgets::Clear,
};
use time::OffsetDateTime;

use crate::{
    eng_struct::metainfo::MetaInfo,
    mode::{
        Controller,
        punch::edit_metainfo::{model::EditMetaInfoModel, view::EditMetaInfoView},
    },
};

#[derive(Default, Debug, Clone, Copy)]
pub enum InputArea {
    #[default]
    TitleArea,
    OwnedBookArea,
    AuthorArea,
}

impl InputArea {
    pub fn switch(&mut self) {
        match self {
            Self::TitleArea => *self = Self::OwnedBookArea,
            Self::OwnedBookArea => *self = Self::AuthorArea,
            Self::AuthorArea => *self = Self::TitleArea,
        }
    }
}

#[derive(Debug)]
pub struct EditMetaInfoController<'a> {
    is_running: bool,
    model: EditMetaInfoModel<'a>,
    input_area: InputArea,
}

impl<'a> EditMetaInfoController<'a> {
    pub fn set_metainfo(&mut self, metainfo: &MetaInfo) {
        self.clear();
        self.model.set_create_date(metainfo.create_date());
        self.model.set_update_date(metainfo.update_date());
        self.model
            .owned_book_mut()
            .insert_str(metainfo.owned_book());
        self.model.author_mut().insert_str(metainfo.author());
        self.model.title_mut().insert_str(metainfo.title());
    }

    pub fn metainfo(&self) -> MetaInfo {
        let mut metainfo = MetaInfo::new();
        metainfo.set_create_date(self.model.create_date());
        metainfo.set_update_date(&OffsetDateTime::now_local().unwrap().date());
        metainfo.set_owned_book(&self.owned_book());
        metainfo.set_author(&self.author());
        metainfo.set_title(&self.title());
        metainfo
    }

    fn owned_book(&self) -> String {
        let mut text = String::new();
        self.model.owned_book().lines().iter().for_each(|line| {
            if !line.trim().is_empty() {
                text.push_str(line.trim());
            }
        });
        text
    }

    fn title(&self) -> String {
        let mut text = String::new();
        self.model.title().lines().iter().for_each(|line| {
            if !line.trim().is_empty() {
                text.push_str(line.trim());
            }
        });
        text
    }

    fn author(&self) -> String {
        let mut text = String::new();
        self.model.author().lines().iter().for_each(|line| {
            if !line.trim().is_empty() {
                text.push_str(line.trim());
            }
        });
        text
    }

    pub fn new() -> Self {
        Self {
            is_running: bool::default(),
            model: EditMetaInfoModel::new(),
            input_area: InputArea::default(),
        }
    }

    pub fn clear(&mut self) {
        self.model.title_mut().clear();
        self.model.author_mut().clear();
        self.model.owned_book_mut().clear();
    }
}

impl<'a> Controller for EditMetaInfoController<'a> {
    type Item = Option<MetaInfo>;

    fn is_running(&self) -> bool {
        self.is_running
    }

    fn set_is_running(&mut self, is_running: bool) {
        self.is_running = is_running
    }

    fn handle_event(&mut self) -> std::io::Result<Self::Item> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Esc => {
                        self.set_is_running(false);
                        self.clear();
                        return Ok(None);
                    }
                    KeyCode::Enter => {
                        self.set_is_running(false);
                        if self.model.author().is_empty()
                            || self.model.owned_book().is_empty()
                            || self.model.title().is_empty()
                        {
                            return Ok(None);
                        } else {
                            return Ok(Some(self.metainfo()));
                        }
                    }
                    KeyCode::Tab => self.input_area.switch(),
                    KeyCode::Backspace
                    | KeyCode::Char(_)
                    | KeyCode::Left
                    | KeyCode::Right
                    | KeyCode::Delete => {
                        match self.input_area {
                            InputArea::TitleArea => self.model.title_mut().input(key_event),
                            InputArea::OwnedBookArea => {
                                self.model.owned_book_mut().input(key_event)
                            }
                            InputArea::AuthorArea => self.model.author_mut().input(key_event),
                        };
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(None)
    }

    fn draw(&self, frame: &mut Frame) {
        let view = EditMetaInfoView::new(
            self.model.create_date(),
            self.model.update_date(),
            self.model.title(),
            self.model.author(),
            self.model.owned_book(),
            self.input_area,
            (50, 50),
        );
        frame.render_widget(Clear, view.area(frame.area()));
        frame.render_widget(&view, frame.area());
    }
}

mod model {
    use ratatui::widgets::{Block, Borders};
    use time::{Date, OffsetDateTime};
    use tui_textarea::{TextArea, WrapMode};

    #[derive(Debug)]
    pub struct EditMetaInfoModel<'a> {
        create_date: Date,
        update_date: Date,
        title: TextArea<'a>,
        author: TextArea<'a>,
        owned_book: TextArea<'a>,
    }

    impl<'a> EditMetaInfoModel<'a> {
        pub fn owned_book_mut(&mut self) -> &mut TextArea<'a> {
            &mut self.owned_book
        }

        pub fn owned_book(&self) -> &TextArea<'a> {
            &self.owned_book
        }

        pub fn author_mut(&mut self) -> &mut TextArea<'a> {
            &mut self.author
        }

        pub fn author(&self) -> &TextArea<'a> {
            &self.author
        }

        pub fn title(&self) -> &TextArea<'a> {
            &self.title
        }

        pub fn title_mut(&mut self) -> &mut TextArea<'a> {
            &mut self.title
        }

        pub fn set_update_date(&mut self, date: &Date) {
            self.update_date = date.to_owned();
        }

        pub fn update_date(&self) -> &Date {
            &self.update_date
        }

        pub fn create_date(&self) -> &Date {
            &self.create_date
        }

        pub fn set_create_date(&mut self, date: &Date) {
            self.create_date = date.to_owned();
        }

        pub fn new() -> Self {
            let mut title = TextArea::default();
            title.set_wrap_mode(WrapMode::Word);
            title.set_block(Block::default().title(" Edit Title ").borders(Borders::ALL));

            let mut author = TextArea::default();
            author.set_wrap_mode(WrapMode::Word);
            author.set_block(
                Block::default()
                    .title(" Edit Author ")
                    .borders(Borders::ALL),
            );

            let mut owned_book = TextArea::default();
            owned_book.set_wrap_mode(WrapMode::Word);
            owned_book.set_block(Block::default().title(" Edit Book ").borders(Borders::ALL));

            let now_date = OffsetDateTime::now_local().unwrap().date();

            Self {
                create_date: now_date,
                update_date: now_date,
                title,
                author,
                owned_book,
            }
        }
    }
}

mod view {
    use ratatui::{
        layout::{Constraint, Direction, Layout, Rect},
        style::{Color, Style, Stylize},
        text::ToSpan,
        widgets::{Block, Borders, Paragraph, Widget},
    };
    use time::Date;
    use tui_textarea::TextArea;

    use crate::mode::{centered_area, punch::edit_metainfo::InputArea};

    #[derive(Debug)]
    pub struct EditMetaInfoView<'a> {
        create_date: &'a Date,
        update_date: &'a Date,
        title: &'a TextArea<'a>,
        author: &'a TextArea<'a>,
        owned_book: &'a TextArea<'a>,
        input_area: InputArea,
        rect: (u16, u16),
    }

    impl<'a> EditMetaInfoView<'a> {
        pub fn new(
            create_date: &'a Date,
            update_date: &'a Date,
            title: &'a TextArea<'a>,
            author: &'a TextArea<'a>,
            owned_book: &'a TextArea<'a>,
            input_area: InputArea,
            rect: (u16, u16),
        ) -> Self {
            Self {
                create_date,
                update_date,
                title,
                author,
                owned_book,
                input_area,
                rect,
            }
        }

        pub fn area(&self, area: Rect) -> Rect {
            centered_area(self.rect.0, self.rect.1, area)
        }
    }

    impl<'a> Widget for &EditMetaInfoView<'a> {
        fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
        where
            Self: Sized,
        {
            let area = self.area(area);

            Block::default()
                .title(" Please enter new information: ")
                .borders(Borders::NONE)
                .bg(Color::DarkGray)
                .render(area, buf);

            let [left_area, right_area] = Layout::default()
                .direction(Direction::Horizontal)
                .margin(1)
                .constraints([Constraint::Percentage(35), Constraint::Fill(1)])
                .areas(area);

            let [create_date_area, update_date_area] = Layout::default()
                .direction(Direction::Vertical)
                .margin(1)
                .constraints([Constraint::Fill(1), Constraint::Fill(1)])
                .areas(left_area);

            Paragraph::new(self.create_date.to_span())
                .block(
                    Block::default()
                        .title(" Create Date ")
                        .borders(Borders::ALL),
                )
                .render(create_date_area, buf);
            Paragraph::new(self.update_date.to_span())
                .block(
                    Block::default()
                        .title(" Update Date ")
                        .borders(Borders::ALL),
                )
                .render(update_date_area, buf);

            let [title_area, owned_book_area, author_area] = Layout::default()
                .direction(Direction::Vertical)
                .margin(1)
                .constraints([
                    Constraint::Fill(1),
                    Constraint::Fill(1),
                    Constraint::Fill(1),
                ])
                .areas(right_area);

            let mut title = self.title.to_owned();
            let mut owned_book = self.owned_book.to_owned();
            let mut author = self.author.to_owned();

            let active_style = Style::default().bg(Color::LightYellow).fg(Color::Black);

            match self.input_area {
                InputArea::TitleArea => title.set_style(active_style),
                InputArea::OwnedBookArea => owned_book.set_style(active_style),
                InputArea::AuthorArea => author.set_style(active_style),
            }

            title.render(title_area, buf);
            owned_book.render(owned_book_area, buf);
            author.render(author_area, buf);
        }
    }
}
