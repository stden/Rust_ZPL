/// Field alignment options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldAlignment {
    #[default]
    Left,
    Right,
    Auto,
}

impl FieldAlignment {
    pub fn from_value(v: i32) -> Option<Self> {
        match v {
            0 => Some(FieldAlignment::Left),
            1 => Some(FieldAlignment::Right),
            2 => Some(FieldAlignment::Auto),
            _ => None,
        }
    }
}
