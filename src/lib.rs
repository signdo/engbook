use ratatui::DefaultTerminal;

use crate::{
    action::{ActionMode, Controller},
    action_info_edit::info_edit_controller::InfoEditController,
    action_paragraph_edit::paragraph_edit_controller::ParagraphEditController,
    action_punch::punch_controller::PunchController,
    action_words_edit::words_edit_controller::WordsEditController,
};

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
    punch_controller: Option<PunchController>,
    info_edit_controller: Option<InfoEditController>,
    paragraph_edit_controller: Option<ParagraphEditController>,
    words_edit_controller: Option<WordsEditController>,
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
        while !self.exit() {
            match self.current_mode {
                ActionMode::PunchMode => PunchController::new().run(terminal, self)?,
                ActionMode::InfoEditMode => InfoEditController::new().run(terminal, self)?,
                ActionMode::WordsEditMode => WordsEditController::new().run(terminal, self)?,
                ActionMode::ParagraphEditMode => {
                    ParagraphEditController::new().run(terminal, self)?
                }
            }
        }
        Ok(())
    }
}
