use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MetaInfo {
    create_date: Date,
    update_date: Date,
    owned_book: String,
    title: String,
    author: String,
}

impl Default for MetaInfo {
    fn default() -> Self {
        let now_date = OffsetDateTime::now_local().unwrap().date();
        Self {
            title: "Untitled".to_string(),
            author: "Anonymous".to_string(),
            create_date: now_date,
            update_date: now_date,
            owned_book: "Untitled".to_owned(),
        }
    }
}

impl MetaInfo {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_date(&self) -> &Date {
        &self.create_date
    }

    pub fn set_create_date(&mut self, date: &Date) {
        self.create_date = date.to_owned();
    }

    pub fn update_date(&self) -> &Date {
        &self.update_date
    }

    pub fn set_update_date(&mut self, date: &Date) {
        self.update_date = date.to_owned();
    }

    pub fn set_owned_book(&mut self, owned_book: &str) {
        if owned_book.is_empty() {
            self.owned_book = "Untitled".to_owned()
        } else {
            self.owned_book = owned_book.to_owned()
        }
    }

    pub fn owned_book(&self) -> &str {
        &self.owned_book
    }

    pub fn set_author(&mut self, author: &str) {
        if author.trim().is_empty() {
            self.author = "Anonymous".to_owned()
        } else {
            self.author = author.to_owned()
        }
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn set_title(&mut self, title: &str) {
        if title.trim().is_empty() {
            self.title = "Untitled".to_owned()
        } else {
            self.title = title.to_owned()
        }
    }

    pub fn title(&self) -> &str {
        &self.title
    }
}
