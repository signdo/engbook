use std::cell::RefCell;

use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Constraint, Direction, Layout},
    style::{Color, Style, Stylize},
    widgets::{Block, Borders, Paragraph, Widget},
};
use tui_textarea::{TextArea, WrapMode};

use crate::widgets::{Controller, centered_area};

#[derive(Debug, Default)]
enum EditMode {
    #[default]
    Key,
    Value,
}

#[derive(Default, Debug)]
pub struct EditWord<'a> {
    eng: RefCell<Option<&'a str>>,
    chs: RefCell<TextArea<'a>>,
    edit_mode: RefCell<EditMode>,
}

impl<'a> EditWord<'a> {
    pub fn new() -> Self {
        let obj = Self::default();
        obj.chs.borrow_mut().set_wrap_mode(WrapMode::Word);
        obj
    }

    fn toggle_edit_mode(&self) {
        let mode = match *self.edit_mode.borrow() {
            EditMode::Key => EditMode::Value,
            EditMode::Value => EditMode::Key,
        };
        *self.edit_mode.borrow_mut() = mode;
    }
}

impl<'a> Controller for EditWord<'a> {
    fn run(
        &self,
        terminal: &mut ratatui::DefaultTerminal,
        app: &mut crate::App,
    ) -> std::io::Result<()> {
        terminal.draw(|frame| frame.render_widget(self, frame.area()))?;

        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Esc => app.toggle_edit_word_mode(),
                    KeyCode::Tab => self.toggle_edit_mode(),
                    KeyCode::Backspace
                    | KeyCode::Char(_)
                    | KeyCode::Left
                    | KeyCode::Right
                    | KeyCode::Delete => {
                        self.chs.borrow_mut().input(key_event);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl<'a> Widget for &EditWord<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let area = centered_area(60, 25, area);
        Block::default()
            .title("Enter a new key-value pair")
            .borders(Borders::NONE)
            .bg(Color::DarkGray)
            .render(area, buf);

        let [left_area, right_area] = Layout::default()
            .direction(Direction::Horizontal)
            .margin(1)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(area);

        let mut key_block = Block::default().title("Key").borders(Borders::ALL);
        let mut value_block = Block::default().title("Value").borders(Borders::ALL);
        let active_style = Style::default().bg(Color::LightYellow).fg(Color::Black);

        match *self.edit_mode.borrow() {
            EditMode::Key => key_block = key_block.style(active_style),
            EditMode::Value => value_block = value_block.style(active_style),
        }

        if let Some(eng) = *self.eng.borrow() {
            Paragraph::new(eng).block(key_block).render(left_area, buf);
        } else {
            Paragraph::new("").block(key_block).render(left_area, buf);
        }
        self.chs.borrow_mut().set_block(value_block);
        self.chs.borrow().render(right_area, buf);
    }
}
