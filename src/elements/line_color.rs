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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_color_to_rgb_black() {
        let color = LineColor::Black;
        assert_eq!(color.to_rgb(), (0, 0, 0));
    }

    #[test]
    fn test_line_color_to_rgb_white() {
        let color = LineColor::White;
        assert_eq!(color.to_rgb(), (255, 255, 255));
    }

    #[test]
    fn test_line_color_from_zpl_black() {
        assert_eq!(LineColor::from_zpl("B"), Some(LineColor::Black));
    }

    #[test]
    fn test_line_color_from_zpl_white() {
        assert_eq!(LineColor::from_zpl("W"), Some(LineColor::White));
    }

    #[test]
    fn test_line_color_from_zpl_invalid() {
        assert_eq!(LineColor::from_zpl("X"), None);
        assert_eq!(LineColor::from_zpl(""), None);
        assert_eq!(LineColor::from_zpl("BLACK"), None);
    }

    #[test]
    fn test_line_color_from_zpl_lowercase() {
        // Test that lowercase is not supported (ZPL is case-sensitive)
        assert_eq!(LineColor::from_zpl("b"), None);
        assert_eq!(LineColor::from_zpl("w"), None);
    }

    #[test]
    fn test_line_color_default() {
        let default_color = LineColor::default();
        assert_eq!(default_color, LineColor::Black);
    }

    #[test]
    #[expect(clippy::clone_on_copy, reason = "Exercise Clone independently of Copy")]
    fn test_line_color_clone() {
        let color = LineColor::White;
        let cloned = color.clone();
        assert_eq!(color, cloned);
    }

    #[test]
    fn test_line_color_copy() {
        let color = LineColor::Black;
        let copied = color;
        assert_eq!(color, copied);
    }

    #[test]
    fn test_line_color_debug() {
        let color = LineColor::White;
        let debug_str = format!("{:?}", color);
        assert!(debug_str.contains("White"));
    }

    #[test]
    fn test_line_color_all_variants_to_rgb() {
        // Ensure all variants produce valid RGB tuples
        for color in [LineColor::Black, LineColor::White] {
            let (r, g, b) = color.to_rgb();
            assert!(matches!((r, g, b), (0, 0, 0) | (255, 255, 255)));
        }
    }
}
