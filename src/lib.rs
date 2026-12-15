use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event},
};

use crate::{action::ActionMode, action_punch::punch_controller};

pub(crate) mod action;
pub(crate) mod action_info_edit;
pub(crate) mod action_paragraph_edit;
pub(crate) mod action_punch;
pub(crate) mod action_words_edit;
pub(crate) mod eng_file;
pub(crate) mod eng_struct;

#[derive(Default, Debug)]
pub struct App {
    exit: bool,
    current_mode: ActionMode,
}

impl App {
    pub fn toggle_info_edit_mode(&mut self) {
        if self.current_mode.eq(&ActionMode::PunchMode) {
            self.current_mode = ActionMode::InfoEditMode
        } else {
            self.current_mode = ActionMode::PunchMode
        }
    }

    pub fn toggle_words_edit_mode(&mut self) {
        if self.current_mode.eq(&ActionMode::PunchMode) {
            self.current_mode = ActionMode::WordsEditMode
        } else {
            self.current_mode = ActionMode::PunchMode
        }
    }

    pub fn toggle_paragraph_edit_mode(&mut self) {
        if self.current_mode.eq(&ActionMode::PunchMode) {
            self.current_mode = ActionMode::ParagraphEditMode
        } else {
            self.current_mode = ActionMode::PunchMode
        }
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_exit(&mut self) {
        self.exit = true;
    }

    pub fn exit(&mut self) -> bool {
        self.exit
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        let punch_controller = punch_controller::Controller::new();

        while !self.exit() {
            terminal.draw(|frame| punch_controller.draw(frame))?;

            if let Event::Key(key_evnet) = event::read()? {
                punch_controller.handle_events(self, key_evnet)?;
            }
        }
        Ok(())
    }
}
