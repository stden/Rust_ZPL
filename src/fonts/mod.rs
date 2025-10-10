//! Bitmap font rendering module for Zebra fonts.
//!
//! This module provides pixel-perfect rendering of Zebra bitmap fonts (A, B, D, E, F, G, H, 0).
//! Each font is defined by its character dimensions and bitmap data.

pub mod bitmap;

pub use bitmap::{BitmapFont, RenderParams, get_bitmap_font, render_text_bitmap};
