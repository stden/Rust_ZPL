//! Zebra bitmap font support
//!
//! This module implements Zebra's bitmap fonts for accurate ZPL rendering.
//! Unlike TrueType fonts, Zebra fonts are fixed-width bitmap fonts with
//! pixel-perfect character matrices.

mod font_data;
pub mod zebra_fonts;

pub use zebra_fonts::{ZebraFont, get_zebra_font};
