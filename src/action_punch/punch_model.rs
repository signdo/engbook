use crate::eng_struct::EngStruct;

#[derive(Default, Debug)]
pub struct Model {
    eng_struct: EngStruct,
}

impl Model {
    pub fn new() -> Self {
        Self::default()
    }
}
