pub(crate) mod eng_file;
pub(crate) mod eng_struct;
pub(crate) mod mode;

use std::{error::Error, path::PathBuf};

use ratatui::DefaultTerminal;

use crate::{
    eng_file::EngFile,
    mode::{AppMode, Controller, punch::PunchController},
};

#[derive(Default, Debug)]
pub struct App {
    exit: bool,
    mode: AppMode,
}

impl App {
    pub fn new() -> Self {
        Self {
            exit: false,
            mode: AppMode::NoUI,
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
        file_path: &PathBuf,
    ) -> Result<(), Box<dyn Error>> {
        let eng_struct = EngFile::new(file_path).read().unwrap();
        let file_name = file_path
            .file_name()
            .map_or("???".to_owned(), |s| s.to_string_lossy().into_owned());
        let mut punch = PunchController::new(&eng_struct, &file_name);
        punch.set_is_running(true);

        while punch.is_running() {
            terminal.draw(|frame| punch.draw(frame))?;
            punch.handle_event()?;
        }

        Ok(())
    }
}
