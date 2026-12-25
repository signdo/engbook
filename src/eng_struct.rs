use serde::{Deserialize, Serialize};

pub(crate) mod contents;
pub(crate) mod metainfo;
pub(crate) mod raw_words;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EngStruct {
    pub contents: contents::Contents,
    pub raw_words: raw_words::RawWords,
    pub metainfo: metainfo::MetaInfo,
}

impl Default for EngStruct {
    fn default() -> Self {
        Self {
            contents: contents::Contents::new(),
            raw_words: raw_words::RawWords::new(),
            metainfo: metainfo::MetaInfo::new(),
        }
    }
}

impl EngStruct {
    pub fn new() -> Self {
        Self::default()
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
        let title = self.metainfo.title();
        let author = self.metainfo.author();
        let body = self.contents.body().join("\n");
        format!("{title}\n{author}\n\n{body}\n")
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
        data.metainfo.set_title(contents.next().unwrap_or(""));
        data.metainfo.set_author(contents.next().unwrap_or(""));
        data.contents.set_body(contents.next().unwrap_or(""));
        data
    }
}
