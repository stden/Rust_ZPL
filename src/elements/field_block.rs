use super::TextAlignment;

/// Field block configuration for text wrapping and alignment

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldBlock {
    /// Maximum text block width in dots (0-9999)
    /// Text longer than this is wrapped to another line
    pub max_width: i32,

    /// Maximum number of text lines (1-9999)
    /// Remaining text is drawn over previous text on last line
    pub max_lines: i32,

    /// Extra spacing between lines in dots (-9999 to 9999)
    /// Positive increases distance, negative decreases
    pub line_spacing: i32,

    /// Text alignment for the text block
    pub alignment: TextAlignment,

    /// Hanging indent for all lines except first, in dots (0-9999)
    pub hanging_indent: i32,
}

impl Default for FieldBlock {
    fn default() -> Self {
        Self {
            max_width: 0,
            max_lines: 1,
            line_spacing: 0,
            alignment: TextAlignment::Left,
            hanging_indent: 0,
        }
    }
}
