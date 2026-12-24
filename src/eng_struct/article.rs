use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Article {
    contents: Vec<String>,
    title: String,
    author: String,
}

impl Default for Article {
    fn default() -> Self {
        Self {
            contents: vec!["Empty".to_string()],
            title: "Untitled".to_string(),
            author: "Anonymous".to_string(),
        }
    }
}

impl Article {
    pub fn new() -> Self {
        Self::default()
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

    pub fn set_contents(&mut self, contents: &str) {
        self.contents = contents
            .lines()
            .filter_map(|line| {
                if line.trim().is_empty() {
                    None
                } else {
                    Some(line.trim().to_owned())
                }
            })
            .collect();
        if self.contents.is_empty() {
            self.contents.push("Empty".to_string());
        }
    }

    pub fn contents(&self) -> Vec<&str> {
        self.contents.iter().map(|s| s.as_str()).collect()
    }

    pub fn get(&self, index: usize) -> Option<&str> {
        self.contents.get(index).map(|s| s.as_str())
    }

    pub fn get_chars(&self, index: usize) -> Option<Vec<char>> {
        if let Some(line) = self.get(index) {
            Some(line.chars().collect())
        } else {
            None
        }
    }

    pub fn len(&self) -> usize {
        self.contents.len()
    }

    pub fn has_prev(&self, index: usize) -> bool {
        if let Some(_) = self.get(index.saturating_sub(1)) {
            true
        } else {
            false
        }
    }

    pub fn get_prev(&self, index: usize) -> Option<&str> {
        if let Some(line) = self.get(index.saturating_sub(1)) {
            Some(line)
        } else {
            None
        }
    }

    pub fn get_prev_chars(&self, index: usize) -> Option<Vec<char>> {
        if let Some(line) = self.get(index.saturating_sub(1)) {
            Some(line.chars().collect())
        } else {
            None
        }
    }

    pub fn has_next(&self, index: usize) -> bool {
        if let Some(_) = self.get(index.saturating_add(1)) {
            true
        } else {
            false
        }
    }

    pub fn get_next(&self, index: usize) -> Option<&str> {
        if let Some(line) = self.get(index.saturating_add(1)) {
            Some(line)
        } else {
            None
        }
    }

    pub fn get_next_chars(&self, index: usize) -> Option<Vec<char>> {
        if let Some(line) = self.get(index.saturating_add(1)) {
            Some(line.chars().collect())
        } else {
            None
        }
    }
}
