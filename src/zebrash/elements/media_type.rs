/// Тип носителя (команда ^MT)
///
/// Определяет тип используемого носителя для печати.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaType {
    /// Thermal transfer (T) - термотрансферная печать
    ThermalTransfer,
    /// Direct thermal (D) - прямая термопечать
    DirectThermal,
}

impl Default for MediaType {
    fn default() -> Self {
        Self::ThermalTransfer
    }
}

impl MediaType {
    /// Парсинг из строки параметра ZPL
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "T" => Some(Self::ThermalTransfer),
            "D" => Some(Self::DirectThermal),
            _ => None,
        }
    }

    /// Преобразование в строку ZPL
    pub fn to_zpl(&self) -> &'static str {
        match self {
            Self::ThermalTransfer => "T",
            Self::DirectThermal => "D",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_media_type_from_str() {
        assert_eq!(MediaType::from_str("T"), Some(MediaType::ThermalTransfer));
        assert_eq!(MediaType::from_str("t"), Some(MediaType::ThermalTransfer));
        assert_eq!(MediaType::from_str("D"), Some(MediaType::DirectThermal));
        assert_eq!(MediaType::from_str("d"), Some(MediaType::DirectThermal));
        assert_eq!(MediaType::from_str("X"), None);
    }

    #[test]
    fn test_media_type_to_zpl() {
        assert_eq!(MediaType::ThermalTransfer.to_zpl(), "T");
        assert_eq!(MediaType::DirectThermal.to_zpl(), "D");
    }

    #[test]
    fn test_default() {
        assert_eq!(MediaType::default(), MediaType::ThermalTransfer);
    }
}
