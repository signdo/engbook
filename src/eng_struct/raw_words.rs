use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct RawWords {
    words: HashMap<String, String>,
}

impl RawWords {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, eng: &str, chs: &str) -> bool {
        if eng.trim().is_empty() || chs.trim().is_empty() {
            return false;
        }
        if self.words.contains_key(eng.trim()) {
            return false;
        }
        self.words
            .insert(eng.trim().to_owned(), chs.trim().to_owned());
        return true;
    }

    pub fn update(&mut self, eng: &str, chs: &str) -> bool {
        if eng.trim().is_empty() || chs.trim().is_empty() {
            return false;
        }
        if let Some(val) = self.words.get_mut(eng.trim()) {
            *val = chs.trim().to_owned();
            true
        } else {
            false
        }
    }

    pub fn delete(&mut self, eng: &str) -> bool {
        if eng.trim().is_empty() {
            return false;
        }
        if self.words.remove(eng.trim()).is_some() {
            true
        } else {
            false
        }
    }

    pub fn count(&self) -> usize {
        self.words.len()
    }

    pub fn words(&self) -> &HashMap<String, String> {
        &self.words
    }
}
