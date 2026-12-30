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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_is_left() {
        assert_eq!(FieldAlignment::default(), FieldAlignment::Left);
    }

    #[test]
    fn test_from_value_left() {
        assert_eq!(FieldAlignment::from_value(0), Some(FieldAlignment::Left));
    }

    #[test]
    fn test_from_value_right() {
        assert_eq!(FieldAlignment::from_value(1), Some(FieldAlignment::Right));
    }

    #[test]
    fn test_from_value_auto() {
        assert_eq!(FieldAlignment::from_value(2), Some(FieldAlignment::Auto));
    }

    #[test]
    fn test_from_value_invalid() {
        assert_eq!(FieldAlignment::from_value(-1), None);
        assert_eq!(FieldAlignment::from_value(3), None);
        assert_eq!(FieldAlignment::from_value(100), None);
    }

    #[test]
    fn test_clone() {
        let align = FieldAlignment::Right;
        let cloned = align;
        assert_eq!(align, cloned);
    }

    #[test]
    fn test_debug_format() {
        let align = FieldAlignment::Auto;
        assert_eq!(format!("{:?}", align), "Auto");
    }
}
