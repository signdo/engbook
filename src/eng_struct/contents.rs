use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Contents {
    body: Vec<String>,
}

impl Default for Contents {
    fn default() -> Self {
        Self {
            body: vec!["Empty".to_string()],
        }
    }
}

impl Contents {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_body(&mut self, body: &str) {
        self.body = body
            .lines()
            .filter_map(|passage| {
                if passage.trim().is_empty() {
                    None
                } else {
                    Some(passage.trim().to_owned())
                }
            })
            .collect();
        if self.body.is_empty() {
            self.body.push("Empty".to_string());
        }
    }

    pub fn replace_paragraph<'a>(
        &'a mut self,
        index: usize,
        paragraph: impl Iterator<Item = &'a String>,
    ) {
        if index.gt(&self.len()) {
            return;
        }
        self.body.remove(index);
        paragraph.enumerate().for_each(|(i, passage)| {
            self.body
                .insert(index.saturating_add(i), passage.to_owned());
        });
    }

    pub fn body(&self) -> Vec<&str> {
        self.body.iter().map(|s| s.as_str()).collect()
    }

    pub fn get_passage(&self, index: usize) -> Option<&str> {
        self.body.get(index).map(|s| s.as_str())
    }

    pub fn get_passage_chars(&self, index: usize) -> Option<Vec<char>> {
        if let Some(passage) = self.get_passage(index) {
            Some(passage.chars().collect())
        } else {
            None
        }
    }

    pub fn len(&self) -> usize {
        self.body.len()
    }

    pub fn has_prev_passage(&self, index: usize) -> bool {
        if let Some(_) = self.get_passage(index.saturating_sub(1)) {
            true
        } else {
            false
        }
    }

    pub fn get_prev_passage(&self, index: usize) -> Option<&str> {
        if let Some(passage) = self.get_passage(index.saturating_sub(1)) {
            Some(passage)
        } else {
            None
        }
    }

    pub fn get_prev_passage_chars(&self, index: usize) -> Option<Vec<char>> {
        if let Some(passage) = self.get_passage(index.saturating_sub(1)) {
            Some(passage.chars().collect())
        } else {
            None
        }
    }

    pub fn has_next_passage(&self, index: usize) -> bool {
        if let Some(_) = self.get_passage(index.saturating_add(1)) {
            true
        } else {
            false
        }
    }

    pub fn get_next_passage(&self, index: usize) -> Option<&str> {
        if let Some(passage) = self.get_passage(index.saturating_add(1)) {
            Some(passage)
        } else {
            None
        }
    }

    pub fn get_next_passage_chars(&self, index: usize) -> Option<Vec<char>> {
        if let Some(passage) = self.get_passage(index.saturating_add(1)) {
            Some(passage.chars().collect())
        } else {
            None
        }
    }
}
