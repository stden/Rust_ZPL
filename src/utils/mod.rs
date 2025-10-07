/// Utility modules for error correction and bit manipulation
///
/// This module provides components for Reed-Solomon error correction,
/// Galois field arithmetic, and bit-level operations.
mod bitlist;
mod galois_field;
mod gf_poly;
mod reed_solomon;

pub use bitlist::Bitlist;
pub use galois_field::GaloisField;
pub use gf_poly::GFPoly;
pub use reed_solomon::ReedSolomon;
