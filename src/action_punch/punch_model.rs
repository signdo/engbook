#[derive(Default, Debug)]
pub struct PunchModel {
    input_char: char,
    content_index: usize,
    inline_char_index: usize,
    error_char_index_list: Vec<usize>,
}

impl PunchModel {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn input_char(&self) -> char {
        self.input_char
    }
    pub fn set_input_char(&mut self, ch: char) {
        self.input_char = ch
    }
    pub fn content_index(&self) -> usize {
        self.content_index
    }
    pub fn set_content_index(&mut self, index: usize) {
        self.content_index = index
    }
    pub fn inline_char_index(&self) -> usize {
        self.inline_char_index
    }
    pub fn set_inline_char_index(&mut self, index: usize) {
        self.inline_char_index = index
    }
    pub fn error_char_index_list(&self) -> &Vec<usize> {
        &self.error_char_index_list
    }
    pub fn push_error_char_index_list(&mut self, index: usize) {
        self.error_char_index_list.push(index);
    }
    pub fn pop_error_char_index_list(&mut self) {
        let _ = self.error_char_index_list.pop();
    }
    pub fn clear_error_char_index_list(&mut self) {
        self.error_char_index_list.clear();
    }
}
