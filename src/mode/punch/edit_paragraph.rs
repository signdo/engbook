use ratatui::{
    Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    widgets::Clear,
};

use crate::mode::{
    Controller,
    punch::edit_paragraph::{model::EditParagraphModel, view::EditParagraphView},
};

#[derive(Default, Debug)]
pub struct EditParagraphController<'a> {
    is_running: bool,
    model: EditParagraphModel<'a>,
}

impl<'a> EditParagraphController<'a> {
    pub fn clear(&mut self) {
        self.model.passage_mut().clear();
    }

    pub fn paragraph(&self) -> Vec<String> {
        self.model
            .passage()
            .lines()
            .iter()
            .filter_map(|line| {
                if !line.trim().is_empty() {
                    Some(line.trim().to_owned())
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn set_passage(&mut self, passage: &str) {
        self.clear();
        self.model.passage_mut().insert_str(passage);
    }

    pub fn new() -> Self {
        Self {
            is_running: bool::default(),
            model: EditParagraphModel::new(),
        }
    }
}

impl<'a> Controller for EditParagraphController<'a> {
    type Item = Option<Vec<String>>;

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
                        self.clear();
                        self.set_is_running(false);
                        return Ok(None);
                    }
                    KeyCode::Char('s') if key_event.modifiers.contains(KeyModifiers::CONTROL) => {
                        self.set_is_running(false);
                        if self.model.passage().is_empty() {
                            return Ok(None);
                        } else {
                            return Ok(Some(self.paragraph()));
                        }
                    }
                    KeyCode::Backspace
                    | KeyCode::Enter
                    | KeyCode::Char(_)
                    | KeyCode::Left
                    | KeyCode::Right
                    | KeyCode::Delete => {
                        self.model.passage_mut().input(key_event);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(None)
    }

    fn draw(&self, frame: &mut Frame) {
        let view = EditParagraphView::new(self.model.passage(), (50, 45));
        frame.render_widget(Clear, view.area(frame.area()));
        frame.render_widget(&view, frame.area());
    }
}

mod model {
    use ratatui::{
        style::{Color, Stylize},
        widgets::{Block, Borders, Padding},
    };
    use tui_textarea::{TextArea, WrapMode};

    #[derive(Default, Debug)]
    pub struct EditParagraphModel<'a> {
        passage: TextArea<'a>,
    }

    impl<'a> EditParagraphModel<'a> {
        pub fn passage(&self) -> &TextArea<'a> {
            &self.passage
        }

        pub fn passage_mut(&mut self) -> &mut TextArea<'a> {
            &mut self.passage
        }

        pub fn new() -> Self {
            let mut passage = TextArea::default();
            passage.set_wrap_mode(WrapMode::Word);
            passage.set_block(
                Block::default()
                    .title(" Edit Paragraph ")
                    .borders(Borders::ALL)
                    .padding(Padding::symmetric(1, 0))
                    .bg(Color::LightYellow)
                    .fg(Color::Black),
            );
            Self { passage }
        }
    }
}

mod view {
    use ratatui::{
        layout::{Constraint, Direction, Layout, Rect},
        style::{Color, Stylize},
        widgets::{Block, Borders, Widget},
    };
    use tui_textarea::TextArea;

    use crate::mode::centered_area;

    #[derive(Debug)]
    pub struct EditParagraphView<'a> {
        passage: &'a TextArea<'a>,
        rect: (u16, u16),
    }

    impl<'a> EditParagraphView<'a> {
        pub fn new(passage: &'a TextArea<'a>, rect: (u16, u16)) -> Self {
            Self { passage, rect }
        }

        pub fn area(&self, area: Rect) -> Rect {
            centered_area(self.rect.0, self.rect.1, area)
        }
    }

    impl<'a> Widget for &EditParagraphView<'a> {
        fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
        where
            Self: Sized,
        {
            let area = self.area(area);
            Block::default()
                .borders(Borders::NONE)
                .bg(Color::DarkGray)
                .render(area, buf);
            let [input_box] = Layout::default()
                .direction(Direction::Horizontal)
                .margin(1)
                .constraints([Constraint::Fill(1)])
                .areas(area);

            self.passage.render(input_box, buf);
        }
    }
}
