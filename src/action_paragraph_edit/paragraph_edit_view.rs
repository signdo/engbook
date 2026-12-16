use ratatui::{Frame, widgets::Widget};

#[derive(Default, Debug)]
pub struct ParagraphEditView;

impl Widget for &ParagraphEditView {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        todo!()
    }
}

impl ParagraphEditView {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}
