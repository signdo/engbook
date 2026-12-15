use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

pub(crate) mod article;
pub(crate) mod raw_words;

#[derive(Debug, Serialize, Deserialize)]
pub struct EngStruct {
    pub article: article::Article,
    pub raw_words: raw_words::RawWords,
    create_datetime: OffsetDateTime,
    update_datetime: OffsetDateTime,
    owned_book: String,
}

impl Default for EngStruct {
    fn default() -> Self {
        Self::new()
    }
}

impl EngStruct {
    pub fn new() -> Self {
        let now_datetime = OffsetDateTime::now_local().unwrap();
        Self {
            article: article::Article::new(),
            raw_words: raw_words::RawWords::new(),
            create_datetime: now_datetime,
            update_datetime: now_datetime,
            owned_book: String::new(),
        }
    }
    pub fn create_datetime(&self) -> &OffsetDateTime {
        &self.create_datetime
    }
    pub fn set_update_datetime(&mut self) {
        self.update_datetime = OffsetDateTime::now_local().unwrap();
    }
    pub fn update_datetime(&self) -> &OffsetDateTime {
        &self.update_datetime
    }
    pub fn set_owned_book(&mut self, owned_book: &str) {
        self.owned_book = owned_book.to_owned();
    }
    pub fn owned_book(&self) -> &str {
        &self.owned_book
    }
    pub fn to_json(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }
    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }
    pub fn to_yaml(&self) -> serde_saphyr::ser::Result<String> {
        serde_saphyr::to_string(self)
    }
    pub fn to_text(&self) -> String {
        let title = self.article.title();
        let contents = self.article.contents().join("\n");
        format!("{title}\n\n{contents}\n")
        // let words = self
        //     .raw_words
        //     .words()
        //     .iter()
        //     .map(|(eng, chs)| format!("{eng}\n{chs}\n"))
        //     .collect::<Vec<String>>()
        //     .join("\n");
        // format!("{title}\n\n{contents}\n\n---\n\n{words}")
    }
}
