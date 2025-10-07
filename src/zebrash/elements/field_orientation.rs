/// Field orientation angles
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldOrientation {
    #[default]
    Normal, // 0 degrees (N)
    Rotate90,  // 90 degrees (R)
    Rotate180, // 180 degrees (I)
    Rotate270, // 270 degrees (B)
}

impl FieldOrientation {
    pub fn from_char(c: char) -> Self {
        match c {
            'N' => FieldOrientation::Normal,
            'R' => FieldOrientation::Rotate90,
            'I' => FieldOrientation::Rotate180,
            'B' => FieldOrientation::Rotate270,
            _ => FieldOrientation::Normal,
        }
    }
}
