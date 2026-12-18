use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct Article {
    contents: Vec<String>,
    title: String,
}

impl Article {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_title(&mut self, title: &str) {
        if title.trim().is_empty() {
            self.title = "Untitled".to_owned()
        }
        self.title = title.to_owned()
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
    }

    pub fn contents(&self) -> &Vec<String> {
        &self.contents
    }

    pub fn get_content(&self, index: usize) -> Option<&String> {
        self.contents.get(index)
    }

    pub fn line_count(&self) -> usize {
        self.contents.len()
    }
}
