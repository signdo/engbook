use ratatui::{Frame, widgets::Widget};

#[derive(Default, Debug)]
pub struct InfoEditView;

impl Widget for &InfoEditView {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        todo!()
    }
}

impl InfoEditView {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}
