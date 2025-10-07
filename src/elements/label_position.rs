/// Label position with X, Y coordinates and positioning flags

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LabelPosition {
    pub x: i32,
    pub y: i32,
    pub calculate_from_bottom: bool,
    pub automatic_position: bool,
}

impl LabelPosition {
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            x,
            y,
            calculate_from_bottom: false,
            automatic_position: false,
        }
    }

    pub fn add(&self, other: LabelPosition) -> LabelPosition {
        LabelPosition {
            x: self.x + other.x,
            y: self.y + other.y,
            calculate_from_bottom: self.calculate_from_bottom,
            automatic_position: self.automatic_position,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_is_zero() {
        let pos = LabelPosition::default();
        assert_eq!(pos.x, 0);
        assert_eq!(pos.y, 0);
        assert!(!pos.calculate_from_bottom);
        assert!(!pos.automatic_position);
    }

    #[test]
    fn test_new_creates_position() {
        let pos = LabelPosition::new(100, 200);
        assert_eq!(pos.x, 100);
        assert_eq!(pos.y, 200);
        assert!(!pos.calculate_from_bottom);
        assert!(!pos.automatic_position);
    }

    #[test]
    fn test_new_with_negative_coordinates() {
        let pos = LabelPosition::new(-50, -100);
        assert_eq!(pos.x, -50);
        assert_eq!(pos.y, -100);
    }

    #[test]
    fn test_add_positions() {
        let pos1 = LabelPosition::new(10, 20);
        let pos2 = LabelPosition::new(5, 15);
        let result = pos1.add(pos2);

        assert_eq!(result.x, 15);
        assert_eq!(result.y, 35);
    }

    #[test]
    fn test_add_preserves_flags() {
        let pos1 = LabelPosition {
            x: 10,
            y: 20,
            calculate_from_bottom: true,
            automatic_position: true,
        };
        let pos2 = LabelPosition::new(5, 15);
        let result = pos1.add(pos2);

        assert!(result.calculate_from_bottom);
        assert!(result.automatic_position);
    }

    #[test]
    fn test_add_with_negative_values() {
        let pos1 = LabelPosition::new(50, 100);
        let pos2 = LabelPosition::new(-20, -30);
        let result = pos1.add(pos2);

        assert_eq!(result.x, 30);
        assert_eq!(result.y, 70);
    }

    #[test]
    fn test_clone() {
        let pos = LabelPosition::new(123, 456);
        let cloned = pos;
        assert_eq!(pos, cloned);
    }

    #[test]
    fn test_equality() {
        let pos1 = LabelPosition::new(10, 20);
        let pos2 = LabelPosition::new(10, 20);
        let pos3 = LabelPosition::new(20, 30);

        assert_eq!(pos1, pos2);
        assert_ne!(pos1, pos3);
    }
}
