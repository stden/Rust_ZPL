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

impl From<FieldOrientation> for super::Orientation {
    fn from(value: FieldOrientation) -> Self {
        match value {
            FieldOrientation::Normal => super::Orientation::Normal,
            FieldOrientation::Rotate90 => super::Orientation::Rotated90,
            FieldOrientation::Rotate180 => super::Orientation::Rotated180,
            FieldOrientation::Rotate270 => super::Orientation::Rotated270,
        }
    }
}

impl From<super::Orientation> for FieldOrientation {
    fn from(value: super::Orientation) -> Self {
        match value {
            super::Orientation::Normal => FieldOrientation::Normal,
            super::Orientation::Rotated90 => FieldOrientation::Rotate90,
            super::Orientation::Rotated180 => FieldOrientation::Rotate180,
            super::Orientation::Rotated270 => FieldOrientation::Rotate270,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::Orientation;

    #[test]
    fn test_from_char() {
        assert_eq!(FieldOrientation::from_char('N'), FieldOrientation::Normal);
        assert_eq!(FieldOrientation::from_char('R'), FieldOrientation::Rotate90);
        assert_eq!(
            FieldOrientation::from_char('I'),
            FieldOrientation::Rotate180
        );
        assert_eq!(
            FieldOrientation::from_char('B'),
            FieldOrientation::Rotate270
        );
        assert_eq!(FieldOrientation::from_char('X'), FieldOrientation::Normal);
    }

    #[test]
    fn test_from_field_orientation_for_orientation() {
        assert_eq!(
            Orientation::from(FieldOrientation::Normal),
            Orientation::Normal
        );
        assert_eq!(
            Orientation::from(FieldOrientation::Rotate90),
            Orientation::Rotated90
        );
        assert_eq!(
            Orientation::from(FieldOrientation::Rotate180),
            Orientation::Rotated180
        );
        assert_eq!(
            Orientation::from(FieldOrientation::Rotate270),
            Orientation::Rotated270
        );
    }

    #[test]
    fn test_from_orientation_for_field_orientation() {
        assert_eq!(
            FieldOrientation::from(Orientation::Normal),
            FieldOrientation::Normal
        );
        assert_eq!(
            FieldOrientation::from(Orientation::Rotated90),
            FieldOrientation::Rotate90
        );
        assert_eq!(
            FieldOrientation::from(Orientation::Rotated180),
            FieldOrientation::Rotate180
        );
        assert_eq!(
            FieldOrientation::from(Orientation::Rotated270),
            FieldOrientation::Rotate270
        );
    }
}
