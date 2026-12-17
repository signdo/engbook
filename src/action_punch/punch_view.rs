use std::collections::HashMap;

use ratatui::{
    layout::{Constraint, Layout},
    style::Stylize,
    text::{Line, Span, Text},
    widgets::{Block, Borders, List, ListItem, Paragraph, Widget},
};

#[derive(Default, Debug)]
pub struct PunchView<'a> {
    title: &'a str,
    book_name: &'a str,
    create_time: &'a str,
    update_time: &'a str,
    previous_content: &'a str,
    current_content: &'a str,
    next_content: &'a str,
    words: HashMap<&'a str, &'a str>,
}

impl<'a> PunchView<'a> {
    pub fn new(
        title: &'a str,
        book_name: &'a str,
        create_time: &'a str,
        update_time: &'a str,
        previous_content: &'a str,
        current_content: &'a str,
        next_content: &'a str,
        words: HashMap<&'a str, &'a str>,
    ) -> Self {
        Self {
            title,
            book_name,
            create_time,
            update_time,
            previous_content,
            current_content,
            next_content,
            words,
        }
    }
}

impl<'a> Widget for &PunchView<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let [left_area, right_area] =
            Layout::horizontal([Constraint::Percentage(35), Constraint::Fill(1)]).areas(area);

        let [info_area, words_area] =
            Layout::vertical([Constraint::Max(6), Constraint::Fill(1)]).areas(left_area);

        Paragraph::new(Text::from(vec![
            Line::from(self.title).cyan(),
            Line::from(vec!["Book Name: ".into(), self.book_name.into()]).left_aligned(),
            Line::from(vec!["Create Time: ".into(), self.create_time.into()]).left_aligned(),
            Line::from(vec!["Update Time: ".into(), self.update_time.into()]).left_aligned(),
        ]))
        .centered()
        .block(Block::bordered().title_top(" Article Information "))
        .render(info_area, buf);

        let mut list_items = Vec::<ListItem>::new();
        for &key in self.words.keys() {
            list_items.push(ListItem::new(vec![
                Span::from(key).into_left_aligned_line(),
                Span::from(*self.words.get(key).unwrap()).into_right_aligned_line(),
            ]));
        }
        List::new(list_items)
            .block(Block::bordered().title_top(" Raw Words "))
            .render(words_area, buf);

        let [top_area, middle_area, bottom_area] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Fill(1),
            Constraint::Fill(1),
        ])
        .areas(right_area);

        Paragraph::new(Text::from(self.previous_content).left_aligned())
            .block(
                Block::new()
                    .borders(Borders::TOP)
                    .title_top(Line::from(" Punch ").centered()),
            )
            .render(top_area, buf);
        Paragraph::new(Text::from(self.current_content).left_aligned()).render(middle_area, buf);
        Paragraph::new(Text::from(self.next_content).left_aligned())
            .block(
                Block::new()
                    .borders(Borders::BOTTOM)
                    .title_bottom(Line::from(" Operations ").centered()),
            )
            .render(bottom_area, buf);
    }
}
