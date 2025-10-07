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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_alignment_from_char_left() {
        assert_eq!(TextAlignment::from_char('L'), TextAlignment::Left);
    }

    #[test]
    fn test_text_alignment_from_char_right() {
        assert_eq!(TextAlignment::from_char('R'), TextAlignment::Right);
    }

    #[test]
    fn test_text_alignment_from_char_center() {
        assert_eq!(TextAlignment::from_char('C'), TextAlignment::Center);
    }

    #[test]
    fn test_text_alignment_from_char_justified() {
        assert_eq!(TextAlignment::from_char('J'), TextAlignment::Justified);
    }

    #[test]
    fn test_text_alignment_from_char_invalid_defaults_to_left() {
        assert_eq!(TextAlignment::from_char('X'), TextAlignment::Left);
        assert_eq!(TextAlignment::from_char('0'), TextAlignment::Left);
        assert_eq!(TextAlignment::from_char(' '), TextAlignment::Left);
    }

    #[test]
    fn test_text_alignment_from_char_lowercase() {
        // Test that lowercase chars also default to Left
        assert_eq!(TextAlignment::from_char('l'), TextAlignment::Left);
        assert_eq!(TextAlignment::from_char('r'), TextAlignment::Left);
    }

    #[test]
    fn test_text_alignment_default() {
        let default_alignment = TextAlignment::default();
        assert_eq!(default_alignment, TextAlignment::Left);
    }

    #[test]
    #[expect(clippy::clone_on_copy, reason = "Exercise Clone independently of Copy")]
    fn test_text_alignment_clone() {
        let alignment = TextAlignment::Center;
        let cloned = alignment.clone();
        assert_eq!(alignment, cloned);
    }

    #[test]
    fn test_text_alignment_copy() {
        let alignment = TextAlignment::Right;
        let copied = alignment;
        assert_eq!(alignment, copied);
    }

    #[test]
    fn test_text_alignment_debug() {
        let alignment = TextAlignment::Justified;
        let debug_str = format!("{:?}", alignment);
        assert!(debug_str.contains("Justified"));
    }
}
