/// Galois Field - Finite field arithmetic for error correction
///
/// Precomputes log and anti-log tables for GF(2^m) arithmetic so multiplication,
/// division, and inversion become constant-time lookups.

#[derive(Debug, Clone)]
pub struct GaloisField {
    primitive: i32,
    size: usize,
    generator_base: usize,
    exp_table: Vec<i32>,
    log_table: Vec<i32>,
}

impl GaloisField {
    pub fn new(primitive: i32, size: usize) -> Self {
        assert!(size.is_power_of_two(), "field size must be a power of two");
        assert!(size > 1, "field size must be greater than 1");

        let mut exp_table = vec![0; size];
        let mut log_table = vec![0; size];

        let mut x = 1i32;
        for item in exp_table.iter_mut().take(size) {
            *item = x;
            x <<= 1;
            if x >= size as i32 {
                x ^= primitive;
                x &= (size as i32) - 1;
            }
        }

        for i in 0..(size - 1) {
            log_table[exp_table[i] as usize] = i as i32;
        }

        Self {
            primitive,
            size,
            generator_base: 1,
            exp_table,
            log_table,
        }
    }

    #[inline]
    pub fn size(&self) -> usize {
        self.size
    }

    #[inline]
    pub fn primitive(&self) -> i32 {
        self.primitive
    }

    #[inline]
    pub fn generator_base(&self) -> usize {
        self.generator_base
    }

    #[inline]
    pub fn exp(&self, power: usize) -> i32 {
        self.exp_table[power % (self.size - 1)]
    }

    #[inline]
    pub fn log(&self, value: i32) -> i32 {
        assert!(value != 0, "log(0) is undefined in a finite field");
        self.log_table[value as usize]
    }

    #[inline]
    pub fn inverse(&self, value: i32) -> i32 {
        assert!(value != 0, "cannot invert zero in a finite field");
        self.exp_table[(self.size - 1 - self.log(value) as usize) % (self.size - 1)]
    }

    #[inline]
    pub fn multiply(&self, a: i32, b: i32) -> i32 {
        if a == 0 || b == 0 {
            return 0;
        }

        let log_sum = self.log(a) + self.log(b);
        self.exp_table[(log_sum as usize) % (self.size - 1)]
    }

    #[inline]
    pub fn add_or_subtract(a: i32, b: i32) -> i32 {
        a ^ b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_field() {
        let gf = GaloisField::new(0x11D, 256); // GF(256) for QR codes
        assert_eq!(gf.size(), 256);
        assert_eq!(gf.primitive(), 0x11D);
        assert_eq!(gf.generator_base(), 1);
    }

    #[test]
    fn test_exp_table() {
        let gf = GaloisField::new(0x11D, 256);
        assert_eq!(gf.exp(0), 1);
        assert_ne!(gf.exp(1), 0);
    }

    #[test]
    fn test_log_table() {
        let gf = GaloisField::new(0x11D, 256);
        let exp_val = gf.exp(5);
        assert_eq!(gf.log(exp_val), 5);
    }

    #[test]
    fn test_multiply() {
        let gf = GaloisField::new(0x11D, 256);
        assert_eq!(gf.multiply(0, 5), 0);
        assert_eq!(gf.multiply(5, 0), 0);
        let result = gf.multiply(3, 7);
        assert_ne!(result, 0);
    }

    #[test]
    fn test_inverse() {
        let gf = GaloisField::new(0x11D, 256);
        let val = 7;
        let inv = gf.inverse(val);
        let product = gf.multiply(val, inv);
        assert_eq!(product, 1);
    }

    #[test]
    fn test_add_or_subtract() {
        assert_eq!(GaloisField::add_or_subtract(5, 3), 5 ^ 3);
        assert_eq!(GaloisField::add_or_subtract(7, 7), 0); // Self-inverse
    }

    #[test]
    #[should_panic(expected = "log(0) is undefined")]
    fn test_log_zero() {
        let gf = GaloisField::new(0x11D, 256);
        gf.log(0);
    }

    #[test]
    #[should_panic(expected = "cannot invert zero")]
    fn test_inverse_zero() {
        let gf = GaloisField::new(0x11D, 256);
        gf.inverse(0);
    }

    #[test]
    #[should_panic(expected = "field size must be a power of two")]
    fn test_new_field_non_power_of_two() {
        GaloisField::new(0x11D, 100);
    }

    #[test]
    #[should_panic(expected = "field size must be greater than 1")]
    fn test_new_field_size_one() {
        GaloisField::new(0x11D, 1);
    }
}
