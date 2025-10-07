/// Reed-Solomon error correction encoding
///
/// The encoder mirrors ZXing's approach: cache generator polynomials so encoding
/// only needs one polynomial division per call.
use super::{GFPoly, GaloisField};
use std::{cell::RefCell, sync::Arc};

#[derive(Debug, Clone)]
pub struct ReedSolomon {
    field: Arc<GaloisField>,
    cached_generators: RefCell<Vec<GFPoly>>,
}

impl ReedSolomon {
    pub fn new(field: GaloisField) -> Self {
        let field = Arc::new(field);
        let generator = GFPoly::with_field(Arc::clone(&field), vec![1]);
        Self {
            field,
            cached_generators: RefCell::new(vec![generator]),
        }
    }

    fn generator_for_degree(&self, degree: usize) -> GFPoly {
        let mut cache = self.cached_generators.borrow_mut();
        if degree >= cache.len() {
            while cache.len() <= degree {
                let last = cache
                    .last()
                    .cloned()
                    .expect("generator cache must start with degree 0 polynomial");
                let power = cache.len() - 1 + self.field.generator_base();
                let term =
                    GFPoly::with_field(Arc::clone(&self.field), vec![1, self.field.exp(power)]);
                cache.push(last.multiply(&term));
            }
        }
        cache[degree].clone()
    }

    pub fn encode(&self, data: &mut [i32], ec_bytes: usize) -> Result<(), String> {
        if ec_bytes == 0 {
            return Err("Number of error correction bytes must be positive".to_string());
        }

        let data_bytes = data
            .len()
            .checked_sub(ec_bytes)
            .ok_or_else(|| "Insufficient buffer space for error correction bytes".to_string())?;

        if data_bytes == 0 {
            return Err("At least one data byte is required to run Reed-Solomon encode".into());
        }

        let generator = self.generator_for_degree(ec_bytes);
        let info_poly = GFPoly::with_field(Arc::clone(&self.field), data[..data_bytes].to_vec())
            .multiply_by_monomial(ec_bytes, 1);
        let remainder = info_poly.divide(&generator)?.1;
        let coefficients = remainder.coefficients();
        let padding = ec_bytes.saturating_sub(coefficients.len());

        for slot in data.iter_mut().skip(data_bytes).take(padding) {
            *slot = 0;
        }
        for (idx, &value) in coefficients.iter().enumerate() {
            data[data_bytes + padding + idx] = value;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_rs() -> ReedSolomon {
        let field = GaloisField::new(0x11D, 256); // GF(256) for QR codes
        ReedSolomon::new(field)
    }

    #[test]
    fn test_new_reed_solomon() {
        let rs = create_test_rs();
        assert_eq!(rs.field.size(), 256);
    }

    #[test]
    fn test_encode_simple() {
        let rs = create_test_rs();
        let mut data = vec![1, 2, 3, 4, 0, 0]; // 4 data bytes, 2 EC bytes
        assert!(rs.encode(&mut data, 2).is_ok());
        // First 4 bytes should be unchanged
        assert_eq!(data[0], 1);
        assert_eq!(data[1], 2);
        assert_eq!(data[2], 3);
        assert_eq!(data[3], 4);
        // EC bytes should be computed (non-zero for this data)
        assert!(data[4] != 0 || data[5] != 0);
    }

    #[test]
    fn test_encode_zero_ec_bytes() {
        let rs = create_test_rs();
        let mut data = vec![1, 2, 3];
        let result = rs.encode(&mut data, 0);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            "Number of error correction bytes must be positive"
        );
    }

    #[test]
    fn test_encode_insufficient_buffer() {
        let rs = create_test_rs();
        let mut data = vec![1, 2]; // Only 2 bytes total
        let result = rs.encode(&mut data, 3); // Request 3 EC bytes
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            "Insufficient buffer space for error correction bytes"
        );
    }

    #[test]
    fn test_encode_no_data_bytes() {
        let rs = create_test_rs();
        let mut data = vec![0, 0]; // All EC, no data
        let result = rs.encode(&mut data, 2);
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            "At least one data byte is required to run Reed-Solomon encode"
        );
    }

    #[test]
    fn test_encode_deterministic() {
        let rs = create_test_rs();
        let mut data1 = vec![5, 10, 15, 20, 0, 0, 0];
        let mut data2 = vec![5, 10, 15, 20, 0, 0, 0];

        rs.encode(&mut data1, 3).unwrap();
        rs.encode(&mut data2, 3).unwrap();

        // Same input should produce same output
        assert_eq!(data1, data2);
    }

    #[test]
    fn test_encode_different_data_different_ec() {
        let rs = create_test_rs();
        let mut data1 = vec![1, 2, 3, 0, 0];
        let mut data2 = vec![4, 5, 6, 0, 0];

        rs.encode(&mut data1, 2).unwrap();
        rs.encode(&mut data2, 2).unwrap();

        // Different input should produce different EC bytes
        assert_ne!(&data1[3..], &data2[3..]);
    }

    #[test]
    fn test_encode_various_ec_counts() {
        let rs = create_test_rs();

        for ec_count in 1..=10 {
            let mut data = vec![1, 2, 3, 4, 5];
            data.extend(vec![0; ec_count]);
            assert!(rs.encode(&mut data, ec_count).is_ok());

            // Verify data bytes unchanged
            assert_eq!(&data[0..5], &[1, 2, 3, 4, 5]);
        }
    }

    #[test]
    fn test_generator_caching() {
        let rs = create_test_rs();

        // Encode with degree 5 (should cache generators 0-5)
        let mut data1 = vec![1, 2, 3, 0, 0, 0, 0, 0];
        rs.encode(&mut data1, 5).unwrap();

        // Encode with degree 3 (should use cached generator)
        let mut data2 = vec![1, 2, 3, 0, 0, 0];
        rs.encode(&mut data2, 3).unwrap();

        // Both should succeed
        assert_eq!(data1[0], 1);
        assert_eq!(data2[0], 1);
    }

    #[test]
    fn test_encode_large_data() {
        let rs = create_test_rs();
        let data_size = 100;
        let ec_size = 20;
        let mut data = vec![42; data_size + ec_size];

        assert!(rs.encode(&mut data, ec_size).is_ok());

        // Verify data portion unchanged
        for byte in data.iter().take(data_size) {
            assert_eq!(*byte, 42);
        }
    }

    #[test]
    fn test_encode_all_zeros() {
        let rs = create_test_rs();
        let mut data = vec![0, 0, 0, 0, 0, 0];

        rs.encode(&mut data, 2).unwrap();

        // For all-zero data, EC should also be zero
        assert_eq!(data[4], 0);
        assert_eq!(data[5], 0);
    }

    #[test]
    fn test_encode_single_data_byte() {
        let rs = create_test_rs();
        let mut data = vec![255, 0, 0];

        assert!(rs.encode(&mut data, 2).is_ok());
        assert_eq!(data[0], 255);
        // EC bytes should be computed
        assert!(data[1] != 0 || data[2] != 0);
    }
}
