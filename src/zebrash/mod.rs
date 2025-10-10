//! Zebrash – structured module skeleton for the Go → Rust migration.
//!
//! This namespace mirrors the package layout of the Go implementation so
//! functionality can be ported incrementally without churn to public APIs.

pub mod drawers;
pub mod elements;
pub mod hex;
pub mod parser;
pub mod printers;

// Re-export commonly used types
pub use elements::{Element, ElementId, LabelInfo};
pub use printers::PrinterState;
