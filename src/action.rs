#[derive(PartialEq, Default, Debug)]
pub enum ActionMode {
    #[default]
    PunchMode,
    InfoEditMode,
    WordsEditMode,
    ParagraphEditMode,
}
