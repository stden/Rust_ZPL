/// Line color for graphic elements
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineColor {
    #[default]
    Black,
    White,
}

impl LineColor {
    /// Convert color to RGB tuple
    pub fn to_rgb(&self) -> (u8, u8, u8) {
        match self {
            LineColor::Black => (0, 0, 0),
            LineColor::White => (255, 255, 255),
        }
    }

    /// Parse color from ZPL color code
    pub fn from_zpl(code: &str) -> Option<Self> {
        match code {
            "B" => Some(LineColor::Black),
            "W" => Some(LineColor::White),
            _ => None,
        }
    }
}
