use ratatui::{Frame, widgets::Widget};

#[derive(Default, Debug)]
pub struct WordsEditView;

impl Widget for &WordsEditView {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        todo!()
    }
}

impl WordsEditView {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}
