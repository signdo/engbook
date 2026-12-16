use crate::eng_struct::EngStruct;

#[derive(Default, Debug)]
pub struct PunchModel {
    eng_struct: EngStruct,
}

impl PunchModel {
    pub fn new() -> Self {
        Self::default()
    }
}
