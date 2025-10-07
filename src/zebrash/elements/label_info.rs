/// Label information containing all elements to be rendered
#[derive(Debug, Clone, Default)]
pub struct LabelInfo {
    pub download_format_name: String,
    pub print_width: i32,
    // Note: Elements will be strongly typed in later phases
    // For now using a placeholder
    pub elements: Vec<String>,
}

impl LabelInfo {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_format_name(mut self, name: String) -> Self {
        self.download_format_name = name;
        self
    }

    pub fn with_print_width(mut self, width: i32) -> Self {
        self.print_width = width;
        self
    }
}
