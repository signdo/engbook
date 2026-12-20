pub(crate) mod eng_file;
pub(crate) mod eng_struct;
pub(crate) mod widgets;

use std::{error::Error, path::PathBuf};

use ratatui::DefaultTerminal;

use crate::{
    eng_file::EngFile,
    widgets::{
        ActionMode, Controller, edit_info::EditInfo, edit_paragraph::EditParagraph,
        edit_words::EditWords, play_punch::PlayPunch,
    },
};

#[derive(Default, Debug)]
pub struct App {
    exit: bool,
    current_mode: ActionMode,
}

impl App {
    pub fn new() -> Self {
        Self {
            exit: false,
            current_mode: ActionMode::default(),
        }
    }

    pub fn toggle_punch_mode(&mut self) {
        match self.current_mode {
            ActionMode::NoUIMode => self.current_mode = ActionMode::PunchMode,
            ActionMode::PunchMode => self.current_mode = ActionMode::NoUIMode,
            _ => {}
        }
    }

    pub fn toggle_info_edit_mode(&mut self) {
        match self.current_mode {
            ActionMode::PunchMode => self.current_mode = ActionMode::EditInfoMode,
            ActionMode::EditInfoMode => self.current_mode = ActionMode::PunchMode,
            _ => {}
        }
    }

    pub fn toggle_words_edit_mode(&mut self) {
        match self.current_mode {
            ActionMode::PunchMode => self.current_mode = ActionMode::EditWordsMode,
            ActionMode::EditWordsMode => self.current_mode = ActionMode::PunchMode,
            _ => {}
        }
    }

    pub fn toggle_paragraph_edit_mode(&mut self) {
        match self.current_mode {
            ActionMode::PunchMode => self.current_mode = ActionMode::EditParagraphMode,
            ActionMode::EditParagraphMode => self.current_mode = ActionMode::PunchMode,
            _ => {}
        }
    }

    pub fn set_exit(&mut self) {
        self.exit = true;
    }

    pub fn exit(&mut self) -> bool {
        self.exit
    }

    pub fn run(
        &mut self,
        terminal: &mut DefaultTerminal,
        input_file_path: &PathBuf,
    ) -> Result<(), Box<dyn Error>> {
        let eng_struct = EngFile::new(input_file_path).read()?;
        let file_name = input_file_path
            .file_name()
            .map_or("???", |s| s.to_str().unwrap_or("???"));

        let play_punch = PlayPunch::new(&eng_struct, file_name);
        let edit_paragraph_mode = EditParagraph::new();
        let edit_words_mode = EditWords::new();
        let edit_info_mode = EditInfo::new();

        while !self.exit() {
            match self.current_mode {
                ActionMode::NoUIMode => self.toggle_punch_mode(),
                ActionMode::PunchMode => play_punch.run(terminal, self)?,
                ActionMode::EditInfoMode => edit_info_mode.run(terminal, self)?,
                ActionMode::EditWordsMode => edit_words_mode.run(terminal, self)?,
                ActionMode::EditParagraphMode => edit_paragraph_mode.run(terminal, self)?,
            }
        }
        Ok(())
    }
}
