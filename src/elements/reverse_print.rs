/// Reverse print flag for elements

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReversePrint {
    pub value: bool,
}

impl ReversePrint {
    pub fn is_reverse_print(&self) -> bool {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_is_false() {
        let rp = ReversePrint::default();
        assert!(!rp.value);
        assert!(!rp.is_reverse_print());
    }

    #[test]
    fn test_is_reverse_print_true() {
        let rp = ReversePrint { value: true };
        assert!(rp.is_reverse_print());
    }

    #[test]
    fn test_is_reverse_print_false() {
        let rp = ReversePrint { value: false };
        assert!(!rp.is_reverse_print());
    }

    #[test]
    fn test_clone() {
        let rp = ReversePrint { value: true };
        let cloned = rp;
        assert_eq!(rp.value, cloned.value);
    }

    #[test]
    fn test_debug_format() {
        let rp = ReversePrint { value: true };
        assert!(format!("{:?}", rp).contains("true"));
    }

    #[test]
    fn test_equality() {
        let rp1 = ReversePrint { value: true };
        let rp2 = ReversePrint { value: true };
        let rp3 = ReversePrint { value: false };

        assert_eq!(rp1, rp2);
        assert_ne!(rp1, rp3);
    }
}
