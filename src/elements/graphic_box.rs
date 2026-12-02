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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::LabelPosition;

    #[test]
    fn test_graphic_box_new() {
        let gb = GraphicBox::new(200, 150);
        assert_eq!(gb.width, 200);
        assert_eq!(gb.height, 150);
        assert_eq!(gb.border_thickness, 1);
    }

    #[test]
    fn test_graphic_box_default() {
        let gb = GraphicBox::default();
        assert_eq!(gb.width, 100);
        assert_eq!(gb.height, 100);
        assert_eq!(gb.border_thickness, 1);
        assert_eq!(gb.corner_rounding, 0);
        assert_eq!(gb.line_color, LineColor::Black);
        assert_eq!(gb.reverse_print, ReversePrint::default());
    }

    #[test]
    fn test_graphic_box_builder() {
        let pos = LabelPosition::new(10, 20);
        let gb = GraphicBox::new(50, 50)
            .with_position(pos)
            .with_border_thickness(5)
            .with_corner_rounding(2)
            .with_line_color(LineColor::White)
            .with_reverse_print(ReversePrint { value: true });

        assert_eq!(gb.position, pos);
        assert_eq!(gb.border_thickness, 5);
        assert_eq!(gb.corner_rounding, 2);
        assert_eq!(gb.line_color, LineColor::White);
        assert_eq!(gb.reverse_print, ReversePrint { value: true });
    }
}
