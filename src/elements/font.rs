use super::FieldOrientation;
use std::collections::HashMap;

/// Font information including name, size, and orientation

#[derive(Debug, Clone, PartialEq)]
pub struct FontInfo {
    pub name: String,
    pub width: f64,
    pub height: f64,
    pub orientation: FieldOrientation,
}

impl Default for FontInfo {
    fn default() -> Self {
        Self {
            name: "A".to_string(),
            width: 0.0,
            height: 0.0,
            orientation: FieldOrientation::Normal,
        }
        .with_adjusted_sizes()
    }
}

impl FontInfo {
    pub fn new(name: String, width: f64, height: f64) -> Self {
        Self {
            name,
            width,
            height,
            orientation: FieldOrientation::Normal,
        }
    }

    /// Get the font size based on orientation
    pub fn get_size(&self) -> f64 {
        match self.orientation {
            FieldOrientation::Rotate90 | FieldOrientation::Rotate270 => {
                self.get_width_to_height_ratio() * self.width
            }
            _ => self.height,
        }
    }

    /// Get the X scale factor
    pub fn get_scale_x(&self) -> f64 {
        if self.width != 0.0 {
            self.get_width_to_height_ratio() * self.width / self.get_size()
        } else {
            1.0
        }
    }

    /// Check if this is a standard Zebra bitmap font
    pub fn is_standard_font(&self) -> bool {
        self.name == "0" || Self::bitmap_font_sizes().contains_key(self.name.as_str())
    }

    /// Adjust font sizes for bitmap fonts
    /// Bitmap fonts (everything other than font 0) cannot be freely scaled
    /// Their size should always divide by their base size without remainder
    pub fn with_adjusted_sizes(mut self) -> Self {
        let bitmap_sizes = Self::bitmap_font_sizes();

        if let Some(&(org_height, org_width)) = bitmap_sizes.get(self.name.as_str()) {
            // Bitmap font
            if self.width == 0.0 && self.height == 0.0 {
                self.width = org_width;
                self.height = org_height;
                return self;
            }

            if self.width == 0.0 {
                self.width = org_width * (self.height / org_height).round().max(1.0);
            } else {
                self.width = org_width * (self.width / org_width).round().max(1.0);
            }

            if self.height == 0.0 {
                self.height = org_height * (self.width / org_width).round().max(1.0);
            } else {
                self.height = org_height * (self.height / org_height).round().max(1.0);
            }
        } else {
            // Scalable font (font 0 or custom)
            // Just set width and height to the same value if one of them is zero
            if self.width == 0.0 {
                self.width = self.height;
            }
            if self.height == 0.0 {
                self.height = self.width;
            }
        }

        self
    }

    fn get_width_to_height_ratio(&self) -> f64 {
        if self.name == "0" || self.name == "GS" {
            1.0
        } else {
            2.0
        }
    }

    /// Bitmap font base sizes: (height, width)
    fn bitmap_font_sizes() -> HashMap<&'static str, (f64, f64)> {
        let mut sizes = HashMap::new();
        sizes.insert("A", (9.0, 5.0));
        sizes.insert("B", (11.0, 7.0));
        sizes.insert("C", (18.0, 10.0));
        sizes.insert("D", (18.0, 10.0));
        sizes.insert("E", (28.0, 15.0));
        sizes.insert("F", (26.0, 13.0));
        sizes.insert("G", (60.0, 40.0));
        sizes.insert("H", (21.0, 13.0));
        sizes.insert("GS", (24.0, 24.0));
        sizes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_info_get_size() {
        let mut font = FontInfo::new("A".to_string(), 10.0, 20.0);
        assert_eq!(font.get_size(), 20.0);

        font.orientation = FieldOrientation::Rotate90;
        assert_eq!(font.get_size(), 20.0);
    }

    #[test]
    fn test_font_info_get_scale_x() {
        let mut font = FontInfo::new("A".to_string(), 10.0, 20.0);
        assert_eq!(font.get_scale_x(), 1.0);

        font.orientation = FieldOrientation::Rotate90;
        assert_eq!(font.get_scale_x(), 1.0);
    }

    #[test]
    fn test_font_info_is_standard_font() {
        let font = FontInfo::new("A".to_string(), 10.0, 20.0);
        assert!(font.is_standard_font());

        let font = FontInfo::new("0".to_string(), 10.0, 20.0);
        assert!(font.is_standard_font());

        let font = FontInfo::new("CUSTOM".to_string(), 10.0, 20.0);
        assert!(!font.is_standard_font());
    }

    #[test]
    fn test_font_info_with_adjusted_sizes_bitmap() {
        let font = FontInfo::new("A".to_string(), 0.0, 0.0).with_adjusted_sizes();
        assert_eq!(font.width, 5.0);
        assert_eq!(font.height, 9.0);

        let font = FontInfo::new("A".to_string(), 10.0, 0.0).with_adjusted_sizes();
        assert_eq!(font.width, 10.0);
        assert_eq!(font.height, 18.0);

        let font = FontInfo::new("A".to_string(), 0.0, 18.0).with_adjusted_sizes();
        assert_eq!(font.width, 10.0);
        assert_eq!(font.height, 18.0);
    }

    #[test]
    fn test_font_info_with_adjusted_sizes_scalable() {
        let font = FontInfo::new("0".to_string(), 0.0, 0.0).with_adjusted_sizes();
        assert_eq!(font.width, 0.0);
        assert_eq!(font.height, 0.0);

        let font = FontInfo::new("0".to_string(), 10.0, 0.0).with_adjusted_sizes();
        assert_eq!(font.width, 10.0);
        assert_eq!(font.height, 10.0);

        let font = FontInfo::new("0".to_string(), 0.0, 20.0).with_adjusted_sizes();
        assert_eq!(font.width, 20.0);
        assert_eq!(font.height, 20.0);
    }

    #[test]
    fn test_width_to_height_ratio_bitmap_font() {
        // Bitmap fonts (not "0" or "GS") should have ratio 2.0
        let font = FontInfo::new("A".to_string(), 10.0, 20.0);
        assert_eq!(font.get_width_to_height_ratio(), 2.0);
    }

    #[test]
    fn test_width_to_height_ratio_gs_font() {
        let font = FontInfo::new("GS".to_string(), 10.0, 20.0);
        assert_eq!(font.get_width_to_height_ratio(), 1.0);
    }

    #[test]
    fn test_get_scale_x_non_zero_width() {
        // When width is non-zero, scale_x = ratio * width / size
        let font = FontInfo::new("0".to_string(), 30.0, 20.0);
        // ratio = 1.0, size = height = 20.0
        // scale_x = 1.0 * 30.0 / 20.0 = 1.5
        assert!((font.get_scale_x() - 1.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_get_scale_x_zero_width() {
        let font = FontInfo::new("0".to_string(), 0.0, 20.0);
        assert_eq!(font.get_scale_x(), 1.0);
    }

    #[test]
    fn test_get_size_rotated_bitmap_font() {
        let mut font = FontInfo::new("B".to_string(), 10.0, 20.0);
        font.orientation = FieldOrientation::Rotate90;
        // ratio = 2.0, size = 2.0 * 10.0 = 20.0
        assert_eq!(font.get_size(), 20.0);

        font.orientation = FieldOrientation::Rotate270;
        assert_eq!(font.get_size(), 20.0);
    }

    #[test]
    fn test_bitmap_font_with_explicit_sizes() {
        let font = FontInfo::new("A".to_string(), 15.0, 27.0).with_adjusted_sizes();
        // Base A: (9.0, 5.0)
        // width = 5.0 * round(15.0/5.0).max(1) = 5.0 * 3 = 15.0
        // height = 9.0 * round(27.0/9.0).max(1) = 9.0 * 3 = 27.0
        assert_eq!(font.width, 15.0);
        assert_eq!(font.height, 27.0);
    }

    #[test]
    fn test_default_font_info() {
        let font = FontInfo::default();
        assert_eq!(font.name, "A");
        // Default is bitmap A: 9x5
        assert_eq!(font.height, 9.0);
        assert_eq!(font.width, 5.0);
    }
}
