/// Ориентация печати (команда ^PO)
///
/// Определяет ориентацию метки на принтере.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrintOrientation {
    /// Normal (N) - обычная ориентация
    Normal,
    /// Rotated (R) - поворот на 180 градусов
    Rotated,
    /// Inverted (I) - зеркальное отображение
    Inverted,
    /// Bottom (B) - считывание снизу
    Bottom,
}

impl Default for PrintOrientation {
    fn default() -> Self {
        Self::Normal
    }
}

impl PrintOrientation {
    /// Парсинг из строки параметра ZPL
    pub fn from_zpl(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "N" => Some(Self::Normal),
            "R" => Some(Self::Rotated),
            "I" => Some(Self::Inverted),
            "B" => Some(Self::Bottom),
            _ => None,
        }
    }

    /// Преобразование в строку ZPL
    pub fn to_zpl(&self) -> &'static str {
        match self {
            Self::Normal => "N",
            Self::Rotated => "R",
            Self::Inverted => "I",
            Self::Bottom => "B",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print_orientation_from_str() {
        assert_eq!(
            PrintOrientation::from_zpl("N"),
            Some(PrintOrientation::Normal)
        );
        assert_eq!(
            PrintOrientation::from_zpl("n"),
            Some(PrintOrientation::Normal)
        );
        assert_eq!(
            PrintOrientation::from_zpl("R"),
            Some(PrintOrientation::Rotated)
        );
        assert_eq!(
            PrintOrientation::from_zpl("I"),
            Some(PrintOrientation::Inverted)
        );
        assert_eq!(
            PrintOrientation::from_zpl("B"),
            Some(PrintOrientation::Bottom)
        );
        assert_eq!(PrintOrientation::from_zpl("X"), None);
    }

    #[test]
    fn test_print_orientation_to_zpl() {
        assert_eq!(PrintOrientation::Normal.to_zpl(), "N");
        assert_eq!(PrintOrientation::Rotated.to_zpl(), "R");
        assert_eq!(PrintOrientation::Inverted.to_zpl(), "I");
        assert_eq!(PrintOrientation::Bottom.to_zpl(), "B");
    }

    #[test]
    fn test_default() {
        assert_eq!(PrintOrientation::default(), PrintOrientation::Normal);
    }
}
