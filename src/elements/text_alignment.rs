/// Text alignment within field blocks
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlignment {
    #[default]
    Left,
    Right,
    Center,
    Justified,
}

impl TextAlignment {
    pub fn from_char(c: char) -> Self {
        match c {
            'L' => TextAlignment::Left,
            'R' => TextAlignment::Right,
            'C' => TextAlignment::Center,
            'J' => TextAlignment::Justified,
            _ => TextAlignment::Left,
        }
    }
}
