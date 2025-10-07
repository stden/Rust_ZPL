use super::{FieldAlignment, FieldBlock, FontInfo, LabelPosition, ReversePrint};

/// Text field element for ZPL rendering
#[derive(Debug, Clone)]
pub struct TextField {
    pub font: FontInfo,
    pub position: LabelPosition,
    pub alignment: FieldAlignment,
    pub text: String,
    pub block: Option<FieldBlock>,
    pub reverse_print: ReversePrint,
}

#[allow(clippy::derivable_impls)]
impl Default for TextField {
    fn default() -> Self {
        Self {
            font: FontInfo::default(),
            position: LabelPosition::default(),
            alignment: FieldAlignment::default(),
            text: String::new(),
            block: None,
            reverse_print: ReversePrint::default(),
        }
    }
}

impl TextField {
    pub fn new(text: String) -> Self {
        Self {
            text,
            ..Default::default()
        }
    }

    pub fn with_font(mut self, font: FontInfo) -> Self {
        self.font = font;
        self
    }

    pub fn with_position(mut self, position: LabelPosition) -> Self {
        self.position = position;
        self
    }

    pub fn with_alignment(mut self, alignment: FieldAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    pub fn with_block(mut self, block: FieldBlock) -> Self {
        self.block = Some(block);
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

    #[test]
    fn test_new_creates_with_text() {
        let field = TextField::new("Hello".to_string());
        assert_eq!(field.text, "Hello");
        assert_eq!(field.font, FontInfo::default());
        assert_eq!(field.position, LabelPosition::default());
        assert_eq!(field.alignment, FieldAlignment::default());
        assert!(field.block.is_none());
    }

    #[test]
    fn test_default_creates_empty() {
        let field = TextField::default();
        assert_eq!(field.text, "");
        assert!(field.block.is_none());
    }

    #[test]
    fn test_with_font() {
        let font = FontInfo::default();
        let field = TextField::new("Test".to_string()).with_font(font.clone());
        assert_eq!(field.font, font);
    }

    #[test]
    fn test_with_position() {
        let pos = LabelPosition {
            x: 100,
            y: 200,
            calculate_from_bottom: false,
            automatic_position: false,
        };
        let field = TextField::new("Test".to_string()).with_position(pos);
        assert_eq!(field.position, pos);
    }

    #[test]
    fn test_with_alignment() {
        let field = TextField::new("Test".to_string()).with_alignment(FieldAlignment::Right);
        assert_eq!(field.alignment, FieldAlignment::Right);
    }

    #[test]
    fn test_with_block() {
        let block = FieldBlock::default();
        let field = TextField::new("Test".to_string()).with_block(block);
        assert!(field.block.is_some());
    }

    #[test]
    fn test_with_reverse_print() {
        let rp = ReversePrint { value: true };
        let field = TextField::new("Test".to_string()).with_reverse_print(rp);
        assert_eq!(field.reverse_print.value, true);
    }

    #[test]
    fn test_builder_pattern_chaining() {
        let field = TextField::new("Chained".to_string())
            .with_position(LabelPosition {
                x: 50,
                y: 100,
                calculate_from_bottom: false,
                automatic_position: false,
            })
            .with_alignment(FieldAlignment::Auto)
            .with_reverse_print(ReversePrint { value: true });

        assert_eq!(field.text, "Chained");
        assert_eq!(field.position.x, 50);
        assert_eq!(field.position.y, 100);
        assert_eq!(field.alignment, FieldAlignment::Auto);
        assert!(field.reverse_print.value);
    }

    #[test]
    fn test_clone() {
        let field = TextField::new("Original".to_string());
        let cloned = field.clone();
        assert_eq!(field.text, cloned.text);
    }
}
