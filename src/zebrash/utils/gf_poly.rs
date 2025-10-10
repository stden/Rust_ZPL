/// Galois Field Polynomial operations
///
/// TODO: Full implementation in Phase 3

use super::GaloisField;

#[derive(Debug, Clone)]
pub struct GFPoly {
    _field: GaloisField,
    _coefficients: Vec<i32>,
}

impl GFPoly {
    pub fn new(_field: GaloisField, _coefficients: Vec<i32>) -> Self {
        Self {
            _field,
            _coefficients,
        }
    }
}
