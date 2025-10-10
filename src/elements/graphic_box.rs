use super::{LabelPosition, LineColor, ReversePrint};

/// Graphic box element for ZPL rendering (^GB command)
#[derive(Debug, Clone)]
pub struct GraphicBox {
    pub position: LabelPosition,
    pub width: i32,
    pub height: i32,
    pub border_thickness: i32,
    pub corner_rounding: i32,
    pub line_color: LineColor,
    pub reverse_print: ReversePrint,
}

impl Default for GraphicBox {
    fn default() -> Self {
        Self {
            position: LabelPosition::default(),
            width: 100,
            height: 100,
            border_thickness: 1,
            corner_rounding: 0,
            line_color: LineColor::Black,
            reverse_print: ReversePrint::default(),
        }
    }
}

impl GraphicBox {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            ..Default::default()
        }
    }

    pub fn with_position(mut self, position: LabelPosition) -> Self {
        self.position = position;
        self
    }

    pub fn with_border_thickness(mut self, thickness: i32) -> Self {
        self.border_thickness = thickness;
        self
    }

    pub fn with_corner_rounding(mut self, rounding: i32) -> Self {
        self.corner_rounding = rounding;
        self
    }

    pub fn with_line_color(mut self, color: LineColor) -> Self {
        self.line_color = color;
        self
    }

    pub fn with_reverse_print(mut self, reverse_print: ReversePrint) -> Self {
        self.reverse_print = reverse_print;
        self
    }
}
