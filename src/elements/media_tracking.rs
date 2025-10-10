/// Режим отслеживания носителя (команда ^MN)
///
/// Определяет способ обнаружения начала метки на рулоне.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaTracking {
    /// Continuous (N) - непрерывная лента без разметки
    Continuous,
    /// Web sensing (Y) - определение по меткам/зазорам
    WebSensing,
    /// Mark sensing (M) - определение по черным меткам
    MarkSensing,
    /// Auto (A) - автоматическое определение
    Auto,
}

impl Default for MediaTracking {
    fn default() -> Self {
        Self::Continuous
    }
}

impl MediaTracking {
    /// Парсинг из строки параметра ZPL
    pub fn from_zpl(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "N" | "CONTINUOUS" => Some(Self::Continuous),
            "Y" | "W" | "WEB" => Some(Self::WebSensing),
            "M" | "MARK" => Some(Self::MarkSensing),
            "A" | "AUTO" => Some(Self::Auto),
            _ => None,
        }
    }

    /// Преобразование в строку ZPL
    pub fn to_zpl(&self) -> &'static str {
        match self {
            Self::Continuous => "N",
            Self::WebSensing => "Y",
            Self::MarkSensing => "M",
            Self::Auto => "A",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_media_tracking_from_str() {
        assert_eq!(
            MediaTracking::from_zpl("N"),
            Some(MediaTracking::Continuous)
        );
        assert_eq!(
            MediaTracking::from_zpl("continuous"),
            Some(MediaTracking::Continuous)
        );
        assert_eq!(
            MediaTracking::from_zpl("Y"),
            Some(MediaTracking::WebSensing)
        );
        assert_eq!(
            MediaTracking::from_zpl("web"),
            Some(MediaTracking::WebSensing)
        );
        assert_eq!(
            MediaTracking::from_zpl("M"),
            Some(MediaTracking::MarkSensing)
        );
        assert_eq!(
            MediaTracking::from_zpl("mark"),
            Some(MediaTracking::MarkSensing)
        );
        assert_eq!(MediaTracking::from_zpl("A"), Some(MediaTracking::Auto));
        assert_eq!(MediaTracking::from_zpl("auto"), Some(MediaTracking::Auto));
        assert_eq!(MediaTracking::from_zpl("X"), None);
    }

    #[test]
    fn test_media_tracking_to_zpl() {
        assert_eq!(MediaTracking::Continuous.to_zpl(), "N");
        assert_eq!(MediaTracking::WebSensing.to_zpl(), "Y");
        assert_eq!(MediaTracking::MarkSensing.to_zpl(), "M");
        assert_eq!(MediaTracking::Auto.to_zpl(), "A");
    }

    #[test]
    fn test_default() {
        assert_eq!(MediaTracking::default(), MediaTracking::Continuous);
    }
}
