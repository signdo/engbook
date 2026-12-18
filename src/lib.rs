pub(crate) mod eng_file;
pub(crate) mod eng_struct;
pub(crate) mod widgets;

use std::{error::Error, path::PathBuf};

use ratatui::DefaultTerminal;

use crate::{
    eng_file::EngFile,
    widgets::{
        ActionMode, Controller, info_edit::InfoEdit, paragraph_edit::ParagraphEdit, punch::Punch,
        words_edit::WordsEdit,
    },
};

#[derive(Default, Debug)]
pub struct App {
    exit: bool,
    current_mode: ActionMode,
}

impl App {
    pub fn toggle_punch_mode(&mut self) {
        match self.current_mode {
            ActionMode::NoUI => self.current_mode = ActionMode::PunchMode,
            ActionMode::PunchMode => self.current_mode = ActionMode::NoUI,
            _ => {}
        }
    }

    pub fn toggle_info_edit_mode(&mut self) {
        match self.current_mode {
            ActionMode::PunchMode => self.current_mode = ActionMode::InfoEditMode,
            ActionMode::InfoEditMode => self.current_mode = ActionMode::PunchMode,
            _ => {}
        }
    }

    pub fn toggle_words_edit_mode(&mut self) {
        match self.current_mode {
            ActionMode::PunchMode => self.current_mode = ActionMode::WordsEditMode,
            ActionMode::WordsEditMode => self.current_mode = ActionMode::PunchMode,
            _ => {}
        }
    }

    pub fn toggle_paragraph_edit_mode(&mut self) {
        match self.current_mode {
            ActionMode::PunchMode => self.current_mode = ActionMode::ParagraphEditMode,
            ActionMode::ParagraphEditMode => self.current_mode = ActionMode::PunchMode,
            _ => {}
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

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<(), Box<dyn Error>> {
        let file_path = PathBuf::from("example/test_article.toml");
        let eng_struct = EngFile::new(&file_path).read()?;

        let punch_mode = Punch::new(&eng_struct, &file_path);
        let paragraph_edit_mode = ParagraphEdit::new();
        let words_edit_mode = WordsEdit::new();
        let info_edit_mode = InfoEdit::new();

        while !self.exit() {
            match self.current_mode {
                ActionMode::NoUI => self.toggle_punch_mode(),
                ActionMode::PunchMode => punch_mode.run(terminal, self)?,
                ActionMode::InfoEditMode => InfoEdit::new().run(terminal, self)?,
                ActionMode::WordsEditMode => WordsEdit::new().run(terminal, self)?,
                ActionMode::ParagraphEditMode => ParagraphEdit::new().run(terminal, self)?,
            }
        }
        Ok(())
    }
}
