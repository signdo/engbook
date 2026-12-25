use ratatui::{
    Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    widgets::Clear,
};

use crate::mode::{
    Controller,
    punch::edit_word::{model::EditWordModel, view::EditWordView},
};

#[derive(Debug)]
pub struct EditWordController<'a> {
    is_running: bool,
    model: EditWordModel<'a>,
}

impl<'a> EditWordController<'a> {
    pub fn set_eng(&mut self, eng: &str) {
        self.model.set_eng(eng);
    }

    pub fn clear(&mut self) {
        self.model.chs_mut().clear();
    }

    fn chs(&mut self) -> String {
        let mut text = String::new();
        self.model.chs().lines().iter().for_each(|line| {
            if !line.trim().is_empty() {
                text.push_str(line.trim());
            }
        });
        text
    }

    pub fn new() -> Self {
        Self {
            is_running: bool::default(),
            model: EditWordModel::new(),
        }
    }
}

impl<'a> Controller for EditWordController<'a> {
    type Item = Option<String>;

    fn set_is_running(&mut self, is_running: bool) {
        self.is_running = is_running
    }

    fn is_running(&self) -> bool {
        self.is_running
    }

    fn handle_event(&mut self) -> std::io::Result<Self::Item> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Esc => {
                        self.clear();
                        self.set_is_running(false);
                        return Ok(None);
                    }
                    KeyCode::Enter => {
                        self.set_is_running(false);
                        if self.model.chs().is_empty() {
                            return Ok(None);
                        } else {
                            return Ok(Some(self.chs()));
                        }
                    }
                    KeyCode::Backspace
                    | KeyCode::Char(_)
                    | KeyCode::Left
                    | KeyCode::Right
                    | KeyCode::Delete => {
                        self.model.chs_mut().input(key_event);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(None)
    }

    fn draw(&self, frame: &mut Frame) {
        let view = EditWordView::new(self.model.eng(), self.model.chs(), (50, 25));
        frame.render_widget(Clear, view.area(frame.area()));
        frame.render_widget(&view, frame.area());
    }
}

mod model {
    use ratatui::{
        style::{Color, Stylize},
        widgets::{Block, Borders},
    };
    use tui_textarea::{TextArea, WrapMode};

    #[derive(Debug, Default)]
    pub struct EditWordModel<'a> {
        eng: String,
        chs: TextArea<'a>,
    }

    impl<'a> EditWordModel<'a> {
        pub fn chs(&self) -> &TextArea<'a> {
            &self.chs
        }

        pub fn chs_mut(&mut self) -> &mut TextArea<'a> {
            &mut self.chs
        }

        pub fn eng(&self) -> &str {
            &self.eng
        }

        pub fn set_eng(&mut self, eng: &str) {
            self.eng = eng.to_owned()
        }

        pub fn new() -> Self {
            let mut chs = TextArea::default();
            chs.set_wrap_mode(WrapMode::Word);
            chs.set_block(
                Block::default()
                    .title(" Chinese Translation ")
                    .borders(Borders::ALL)
                    .bg(Color::LightYellow)
                    .fg(Color::Black),
            );
            Self {
                eng: String::default(),
                chs,
            }
        }
    }
}

mod view {
    use ratatui::{
        layout::{Constraint, Direction, Layout, Rect},
        style::{Color, Stylize},
        widgets::{Block, Borders, Paragraph, Widget},
    };
    use tui_textarea::TextArea;

    use crate::mode::centered_area;

    #[derive(Debug)]
    pub struct EditWordView<'a> {
        eng: &'a str,
        chs: &'a TextArea<'a>,
        rect: (u16, u16),
    }

    impl<'a> EditWordView<'a> {
        pub fn new(eng: &'a str, chs: &'a TextArea, rect: (u16, u16)) -> Self {
            Self { eng, chs, rect }
        }

        pub fn area(&self, area: Rect) -> Rect {
            centered_area(self.rect.0, self.rect.1, area)
        }
    }

    impl<'a> Widget for &EditWordView<'a> {
        fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
        where
            Self: Sized,
        {
            let area = self.area(area);

            Block::default()
                .title(" Please enter Chinese translation of the word: ")
                .borders(Borders::NONE)
                .bg(Color::DarkGray)
                .render(area, buf);

            let [left_area, right_area] = Layout::default()
                .direction(Direction::Horizontal)
                .margin(1)
                .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                .areas(area);

            Paragraph::new(self.eng)
                .block(
                    Block::default()
                        .title(" English Word ")
                        .borders(Borders::ALL),
                )
                .render(left_area, buf);

            self.chs.render(right_area, buf);
        }
    }
}
