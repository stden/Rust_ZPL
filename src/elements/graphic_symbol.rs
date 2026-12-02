use super::FieldOrientation;

/// Pending graphic symbol configuration prepared by ^GS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GraphicSymbol {
    pub width: u32,
    pub height: u32,
    pub orientation: FieldOrientation,
}
