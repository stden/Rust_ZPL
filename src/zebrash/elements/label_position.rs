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
