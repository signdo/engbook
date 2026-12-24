use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};

pub(crate) mod article;
pub(crate) mod raw_words;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EngStruct {
    pub article: article::Article,
    pub raw_words: raw_words::RawWords,
    create_date: Date,
    update_date: Date,
    owned_book: String,
}

impl Default for EngStruct {
    fn default() -> Self {
        let now_date = OffsetDateTime::now_local().unwrap().date();
        Self {
            article: article::Article::new(),
            raw_words: raw_words::RawWords::new(),
            create_date: now_date,
            update_date: now_date,
            owned_book: "Untitled".to_owned(),
        }
    }
}

impl EngStruct {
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

    pub fn to_json(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(contents: &str) -> serde_json::Result<Self> {
        Ok(serde_json::from_str(contents)?)
    }

    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    pub fn from_toml(contents: &str) -> Result<Self, toml::de::Error> {
        Ok(toml::from_str(contents)?)
    }

    pub fn to_yaml(&self) -> serde_saphyr::ser::Result<String> {
        serde_saphyr::to_string(self)
    }

    pub fn from_yaml(contents: &str) -> Result<Self, serde_saphyr::DeserializeError> {
        Ok(serde_saphyr::from_str(contents)?)
    }

    pub fn to_text(&self) -> String {
        let title = self.article.title();
        let author = self.article.author();
        let contents = self.article.contents().join("\n");
        format!("{title}\n{author}\n\n{contents}\n")
    }

    pub fn from_text(contents: &str) -> Self {
        let mut data = Self::new();
        let mut contents = contents.lines().filter_map(|line| {
            if line.trim().is_empty() {
                None
            } else {
                Some(line.trim())
            }
        });
        data.article.set_title(contents.next().unwrap_or(""));
        data.article.set_author(contents.next().unwrap_or(""));
        data.article.set_contents(contents.next().unwrap_or(""));
        data
    }
}
