/// Galois Field Polynomial operations
///
/// Implements the arithmetic needed for Reed-Solomon style error correction.
use std::sync::Arc;

use super::GaloisField;

#[derive(Debug, Clone)]
pub struct GFPoly {
    field: Arc<GaloisField>,
    coefficients: Vec<i32>,
}

impl GFPoly {
    /// Creates a polynomial backed by an owned [`GaloisField`].
    pub fn new(field: GaloisField, coefficients: Vec<i32>) -> Self {
        Self::with_field(Arc::new(field), coefficients)
    }

    /// Creates a polynomial that shares the provided [`GaloisField`].
    pub fn with_field(field: Arc<GaloisField>, coefficients: Vec<i32>) -> Self {
        let coefficients = Self::normalize(coefficients);
        Self {
            field,
            coefficients,
        }
    }

    /// Returns a reference-counted pointer to the underlying field.
    pub fn field(&self) -> &Arc<GaloisField> {
        &self.field
    }

    /// Coefficients are stored from the leading term to the constant term.
    pub fn coefficients(&self) -> &[i32] {
        &self.coefficients
    }

    #[inline]
    pub fn degree(&self) -> usize {
        self.coefficients.len() - 1
    }

    #[inline]
    pub fn is_zero(&self) -> bool {
        self.coefficients[0] == 0
    }

    #[inline]
    pub fn leading_coefficient(&self) -> i32 {
        self.coefficients[0]
    }

    /// Returns the coefficient for the given degree (0 == constant term).
    pub fn coefficient(&self, degree: usize) -> i32 {
        assert!(
            degree <= self.degree(),
            "requested degree exceeds polynomial degree"
        );
        let idx = self.degree() - degree;
        self.coefficients[idx]
    }

    pub fn zero(field: Arc<GaloisField>) -> Self {
        Self::with_field(field, vec![0])
    }

    pub fn monomial(field: Arc<GaloisField>, degree: usize, coefficient: i32) -> Self {
        if coefficient == 0 {
            return Self::zero(field);
        }
        let mut coefficients = vec![0; degree + 1];
        coefficients[0] = coefficient;
        Self::with_field(field, coefficients)
    }

    pub fn add_or_subtract(&self, other: &GFPoly) -> GFPoly {
        self.ensure_same_field(other);
        if self.is_zero() {
            return other.clone();
        }
        if other.is_zero() {
            return self.clone();
        }

        let (large, small) = if self.coefficients.len() > other.coefficients.len() {
            (&self.coefficients, &other.coefficients)
        } else {
            (&other.coefficients, &self.coefficients)
        };
        let len_diff = large.len() - small.len();
        let mut result = Vec::with_capacity(large.len());
        result.extend_from_slice(&large[..len_diff]);
        for i in len_diff..large.len() {
            result.push(GaloisField::add_or_subtract(large[i], small[i - len_diff]));
        }
        GFPoly::with_field(Arc::clone(&self.field), result)
    }

    pub fn multiply(&self, other: &GFPoly) -> GFPoly {
        self.ensure_same_field(other);
        if self.is_zero() || other.is_zero() {
            return GFPoly::zero(Arc::clone(&self.field));
        }

        let a = &self.coefficients;
        let b = &other.coefficients;
        let mut product = vec![0; a.len() + b.len() - 1];

        for (i, &ac) in a.iter().enumerate() {
            if ac == 0 {
                continue;
            }
            for (j, &bc) in b.iter().enumerate() {
                if bc == 0 {
                    continue;
                }
                let term = self.field.multiply(ac, bc);
                product[i + j] = GaloisField::add_or_subtract(product[i + j], term);
            }
        }

        GFPoly::with_field(Arc::clone(&self.field), product)
    }

    pub fn multiply_by_monomial(&self, degree: usize, coefficient: i32) -> GFPoly {
        if coefficient == 0 {
            return GFPoly::zero(Arc::clone(&self.field));
        }
        let mut result = Vec::with_capacity(self.coefficients.len() + degree);
        for &value in &self.coefficients {
            result.push(self.field.multiply(value, coefficient));
        }
        result.resize(result.len() + degree, 0);
        GFPoly::with_field(Arc::clone(&self.field), result)
    }

    pub fn divide(&self, other: &GFPoly) -> Result<(GFPoly, GFPoly), &'static str> {
        self.ensure_same_field(other);
        if other.is_zero() {
            return Err("cannot divide by zero polynomial");
        }

        let mut quotient = GFPoly::zero(Arc::clone(&self.field));
        let mut remainder = self.clone();
        let denominator_leading = other.leading_coefficient();
        let inverse_denominator = self.field.inverse(denominator_leading);

        while remainder.degree() >= other.degree() && !remainder.is_zero() {
            let degree_diff = remainder.degree() - other.degree();
            let scale = self
                .field
                .multiply(remainder.leading_coefficient(), inverse_denominator);
            let term = other.multiply_by_monomial(degree_diff, scale);
            let iteration_quot = GFPoly::monomial(Arc::clone(&self.field), degree_diff, scale);
            quotient = quotient.add_or_subtract(&iteration_quot);
            remainder = remainder.add_or_subtract(&term);
        }

        Ok((quotient, remainder))
    }

    fn normalize(mut coefficients: Vec<i32>) -> Vec<i32> {
        if coefficients.is_empty() {
            return vec![0];
        }
        let leading = coefficients.iter().position(|&c| c != 0);
        match leading {
            Some(0) => coefficients,
            Some(idx) => {
                coefficients.drain(0..idx);
                coefficients
            }
            None => vec![0],
        }
    }

    fn ensure_same_field(&self, other: &GFPoly) {
        debug_assert_eq!(self.field.size(), other.field.size());
        debug_assert_eq!(self.field.primitive(), other.field.primitive());
        debug_assert_eq!(self.field.generator_base(), other.field.generator_base());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_field() -> Arc<GaloisField> {
        Arc::new(GaloisField::new(0x11D, 256))
    }

    #[test]
    fn test_new_poly() {
        let field = create_test_field();
        let poly = GFPoly::new(field.as_ref().clone(), vec![1, 2, 3]);
        assert_eq!(poly.coefficients(), &[1, 2, 3]);
        assert_eq!(poly.degree(), 2);
    }

    #[test]
    fn test_zero_poly() {
        let field = create_test_field();
        let poly = GFPoly::zero(field.clone());
        assert!(poly.is_zero());
        assert_eq!(poly.degree(), 0);
        assert_eq!(poly.leading_coefficient(), 0);
    }

    #[test]
    fn test_monomial() {
        let field = create_test_field();
        let poly = GFPoly::monomial(field.clone(), 3, 5);
        assert_eq!(poly.degree(), 3);
        assert_eq!(poly.leading_coefficient(), 5);
        assert_eq!(poly.coefficient(0), 0);
        assert_eq!(poly.coefficient(3), 5);
    }

    #[test]
    fn test_monomial_zero_coefficient() {
        let field = create_test_field();
        let poly = GFPoly::monomial(field.clone(), 5, 0);
        assert!(poly.is_zero());
    }

    #[test]
    fn test_add_or_subtract() {
        let field = create_test_field();
        let p1 = GFPoly::with_field(field.clone(), vec![1, 2, 3]);
        let p2 = GFPoly::with_field(field.clone(), vec![4, 5]);
        let result = p1.add_or_subtract(&p2);
        assert_eq!(result.degree(), 2);
    }

    #[test]
    fn test_add_zero() {
        let field = create_test_field();
        let p1 = GFPoly::with_field(field.clone(), vec![1, 2, 3]);
        let zero = GFPoly::zero(field.clone());
        let result = p1.add_or_subtract(&zero);
        assert_eq!(result.coefficients(), p1.coefficients());
    }

    #[test]
    fn test_multiply() {
        let field = create_test_field();
        let p1 = GFPoly::with_field(field.clone(), vec![1, 2]);
        let p2 = GFPoly::with_field(field.clone(), vec![3, 4]);
        let result = p1.multiply(&p2);
        assert_eq!(result.degree(), 2);
    }

    #[test]
    fn test_multiply_sparse_polynomials() {
        let field = create_test_field();
        let a = GFPoly::with_field(field.clone(), vec![1, 0, 1]);
        let b = GFPoly::with_field(field, vec![1, 0]);
        // (x² + 1) · x = x³ + x
        assert_eq!(a.multiply(&b).coefficients(), &[1, 0, 1, 0]);
    }

    #[test]
    fn test_multiply_zero() {
        let field = create_test_field();
        let p1 = GFPoly::with_field(field.clone(), vec![1, 2, 3]);
        let zero = GFPoly::zero(field.clone());
        let result = p1.multiply(&zero);
        assert!(result.is_zero());
    }

    #[test]
    fn test_multiply_by_monomial() {
        let field = create_test_field();
        let poly = GFPoly::with_field(field.clone(), vec![1, 2, 3]);
        let result = poly.multiply_by_monomial(2, 5);
        assert_eq!(result.degree(), poly.degree() + 2);
    }

    #[test]
    fn test_multiply_by_monomial_zero() {
        let field = create_test_field();
        let poly = GFPoly::with_field(field.clone(), vec![1, 2, 3]);
        let result = poly.multiply_by_monomial(2, 0);
        assert!(result.is_zero());
    }

    #[test]
    fn test_divide() {
        let field = create_test_field();
        let dividend = GFPoly::with_field(field.clone(), vec![1, 2, 3, 4]);
        let divisor = GFPoly::with_field(field.clone(), vec![1, 2]);
        let (quotient, remainder) = dividend.divide(&divisor).unwrap();
        assert!(quotient.degree() <= dividend.degree());
        assert!(remainder.degree() < divisor.degree() || remainder.is_zero());
    }

    #[test]
    fn test_divide_by_zero() {
        let field = create_test_field();
        let dividend = GFPoly::with_field(field.clone(), vec![1, 2, 3]);
        let zero = GFPoly::zero(field.clone());
        assert!(dividend.divide(&zero).is_err());
    }

    #[test]
    fn test_normalize_empty() {
        let coeffs = GFPoly::normalize(vec![]);
        assert_eq!(coeffs, vec![0]);
    }

    #[test]
    fn test_normalize_leading_zeros() {
        let coeffs = GFPoly::normalize(vec![0, 0, 1, 2, 3]);
        assert_eq!(coeffs, vec![1, 2, 3]);
    }

    #[test]
    fn test_normalize_all_zeros() {
        let coeffs = GFPoly::normalize(vec![0, 0, 0]);
        assert_eq!(coeffs, vec![0]);
    }

    #[test]
    fn test_field_accessor() {
        // Test case for lines 30-31: field() method accessor
        let field = create_test_field();
        let poly = GFPoly::with_field(field.clone(), vec![1, 2, 3]);
        let retrieved_field = poly.field();
        assert_eq!(retrieved_field.size(), field.size());
        assert_eq!(retrieved_field.primitive(), field.primitive());
    }
}
