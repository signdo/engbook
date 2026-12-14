use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
};

pub(crate) mod eng_file;
pub(crate) mod eng_struct;
pub(crate) mod eng_widgets;
pub(crate) mod ui;

#[derive(Default, Debug)]
pub struct App {
    exit: bool,
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn exit(&mut self) {
        self.exit = true;
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        match event::read()? {
            Event::Key(key_evnet) if key_evnet.kind == KeyEventKind::Press => {
                match key_evnet.code {
                    KeyCode::Esc => self.exit(),
                    KeyCode::Char(_) => {}
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        ui::read_ui(frame);
    }
}
