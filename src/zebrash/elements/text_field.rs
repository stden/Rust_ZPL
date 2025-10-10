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
