pub(crate) mod eng_file;
pub(crate) mod eng_struct;
pub(crate) mod widgets;

use std::{cell::RefCell, error::Error, path::PathBuf, rc::Rc};

use ratatui::DefaultTerminal;

use crate::{
    eng_file::EngFile,
    eng_struct::EngStruct,
    widgets::{
        ActionMode, Controller, edit_info::EditInfo, edit_paragraph::EditParagraph,
        edit_word::EditWord, play_punch::PlayPunch,
    },
};

#[derive(Default, Debug)]
pub struct App {
    exit: bool,
    current_mode: ActionMode,

    edit_word: Option<(String, String)>,
}

impl App {
    pub fn new() -> Self {
        Self {
            exit: false,
            current_mode: ActionMode::default(),
            edit_word: None,
        }
    }

    pub fn edit_word(&self) -> Option<(&str, &str)> {
        if let Some((s1, s2)) = &self.edit_word {
            Some((s1.as_str(), s2.as_str()))
        } else {
            None
        }
    }

    pub fn toggle_punch_mode(&mut self) {
        match self.current_mode {
            ActionMode::NoUIMode => self.current_mode = ActionMode::PunchMode,
            ActionMode::PunchMode => self.current_mode = ActionMode::NoUIMode,
            _ => {}
        }
    }

    pub fn toggle_edit_info_mode(&mut self) {
        match self.current_mode {
            ActionMode::PunchMode => self.current_mode = ActionMode::EditInfoMode,
            ActionMode::EditInfoMode => self.current_mode = ActionMode::PunchMode,
            _ => {}
        }
    }

    pub fn toggle_edit_word_mode(&mut self) {
        match self.current_mode {
            ActionMode::PunchMode => self.current_mode = ActionMode::EditWordMode,
            ActionMode::EditWordMode => self.current_mode = ActionMode::PunchMode,
            _ => {}
        }
    }

    pub fn toggle_edit_paragraph_mode(&mut self) {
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
        let edit_words_mode = EditWord::new();
        let edit_info_mode = EditInfo::new();

        while !self.exit() {
            match self.current_mode {
                ActionMode::NoUIMode => self.toggle_punch_mode(),
                ActionMode::PunchMode => {
                    play_punch.run(terminal, self)?;
                    if let Some(eng) = play_punch.pinned_word() {
                        self.edit_word = Some((eng, String::new()))
                    }
                }
                ActionMode::EditInfoMode => edit_info_mode.run(terminal, self)?,
                ActionMode::EditWordMode => {
                    edit_words_mode.run(terminal, self)?;
                    if let Some(chs) = edit_words_mode.chs() {
                        if let Some(eng) = play_punch.pinned_word() {
                            self.edit_word = Some((eng, chs))
                        } else {
                            self.edit_word = None
                        }
                    }
                }
                ActionMode::EditParagraphMode => edit_paragraph_mode.run(terminal, self)?,
            }
        }
        Ok(())
    }
}
