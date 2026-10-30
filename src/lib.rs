#![feature(let_chains)]

/// ZPL (Zebra Printer Language) parser and converter
///
/// This library provides functionality to parse and convert ZPL commands
// Zebrash module structure (drawers, elements, parser, printers)
pub mod drawers;
pub mod elements;
pub mod hex;
pub mod parser;
pub mod printers;
pub mod utils;

// Re-export commonly used types
pub use elements::{Element, ElementId, LabelInfo};
pub use printers::PrinterState;

// Original simple ZPL parser (kept for backward compatibility)
// Represents a ZPL command
#[derive(Debug, PartialEq, Clone)]
pub enum ZplCommand {
    /// Start of format (^XA)
    StartFormat,
    /// End of format (^XZ)
    EndFormat,
    /// Field Origin - x, y coordinates (^FO)
    FieldOrigin { x: i32, y: i32 },
    /// Font selection (^A) - font_type, height, width
    Font {
        font_type: char,
        height: u32,
        width: u32,
    },
    /// Field Data (^FD)
    FieldData(String),
    /// Field Separator (^FS)
    FieldSeparator,
    /// Graphic Box (^GB) - width, height, thickness, color, rounding
    GraphicBox {
        width: u32,
        height: u32,
        thickness: u32,
        color: char,
        rounding: u32,
    },
    /// Graphic Circle (^GC) - diameter, thickness, color
    GraphicCircle {
        diameter: u32,
        thickness: u32,
        color: char,
    },
    /// Graphic Diagonal Line (^GD) - width, height, thickness, color, orientation
    GraphicDiagonalLine {
        width: u32,
        height: u32,
        thickness: u32,
        color: char,
        orientation: char,
    },
}

/// Represents a ZPL document
#[derive(Debug, PartialEq)]
pub struct ZplDocument {
    pub commands: Vec<ZplCommand>,
}

impl ZplDocument {
    /// Create a new empty ZPL document
    pub fn new() -> Self {
        ZplDocument {
            commands: Vec::new(),
        }
    }

    /// Add a command to the document
    pub fn add_command(&mut self, command: ZplCommand) {
        self.commands.push(command);
    }

    /// Check if the document is valid (starts with ^XA and ends with ^XZ)
    pub fn is_valid(&self) -> bool {
        if self.commands.is_empty() {
            return false;
        }

        matches!(self.commands.first(), Some(ZplCommand::StartFormat))
            && matches!(self.commands.last(), Some(ZplCommand::EndFormat))
    }

    /// Parse a ZPL string into a ZplDocument
    pub fn parse(zpl: &str) -> Result<Self, String> {
        let mut doc = ZplDocument::new();
        let content = zpl.trim();

        if !content.starts_with("^XA") {
            return Err("ZPL must start with ^XA".to_string());
        }

        if !content.ends_with("^XZ") {
            return Err("ZPL must end with ^XZ".to_string());
        }

        // Simple tokenization by splitting on ^
        let parts: Vec<&str> = content.split('^').filter(|s| !s.is_empty()).collect();

        for part in parts {
            if part.starts_with("XA") {
                doc.add_command(ZplCommand::StartFormat);
            } else if part.starts_with("XZ") {
                doc.add_command(ZplCommand::EndFormat);
            } else if let Some(coords_str) = part.strip_prefix("FO") {
                // Parse coordinates from FO command
                let coords = coords_str.trim();
                let parts: Vec<&str> = coords.split(',').collect();
                if parts.len() == 2
                    && let (Ok(x), Ok(y)) = (parts[0].parse::<i32>(), parts[1].parse::<i32>())
                {
                    doc.add_command(ZplCommand::FieldOrigin { x, y });
                }
            } else if part.starts_with("A") && part.len() > 1 && !part.starts_with("A ") {
                // Parse font command (e.g., A0,30,20)
                let params = &part[1..];
                if let Some(font_type) = params.chars().next() {
                    let rest = &params[1..];
                    if let Some(stripped) = rest.strip_prefix(',') {
                        let parts: Vec<&str> = stripped.split(',').collect();
                        if parts.len() >= 2
                            && let (Ok(height), Ok(width)) =
                                (parts[0].parse::<u32>(), parts[1].parse::<u32>())
                        {
                            doc.add_command(ZplCommand::Font {
                                font_type,
                                height,
                                width,
                            });
                        }
                    }
                }
            } else if let Some(data_str) = part.strip_prefix("FD") {
                // Parse field data
                let data = data_str.trim();
                doc.add_command(ZplCommand::FieldData(data.to_string()));
            } else if part.starts_with("FS") {
                doc.add_command(ZplCommand::FieldSeparator);
            } else if let Some(params_str) = part.strip_prefix("GB") {
                let params: Vec<&str> = params_str.split(',').collect();
                if params.len() >= 2 {
                    let width = params.first().and_then(|s| s.parse().ok()).unwrap_or(0);
                    let height = params.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
                    let thickness = params.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
                    let color = params.get(3).and_then(|s| s.chars().next()).unwrap_or('B');
                    let rounding = params.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
                    doc.add_command(ZplCommand::GraphicBox {
                        width,
                        height,
                        thickness,
                        color,
                        rounding,
                    });
                }
            } else if let Some(params_str) = part.strip_prefix("GC") {
                let params: Vec<&str> = params_str.split(',').collect();
                let diameter = params.first().and_then(|s| s.parse().ok()).unwrap_or(3);
                let thickness = params.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
                let color = params.get(2).and_then(|s| s.chars().next()).unwrap_or('B');
                doc.add_command(ZplCommand::GraphicCircle {
                    diameter,
                    thickness,
                    color,
                });
            } else if let Some(params_str) = part.strip_prefix("GD") {
                let params: Vec<&str> = params_str.split(',').collect();
                let width = params.first().and_then(|s| s.parse().ok()).unwrap_or(1);
                let height = params.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
                let thickness = params.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
                let color = params.get(3).and_then(|s| s.chars().next()).unwrap_or('B');
                let orientation = params.get(4).and_then(|s| s.chars().next()).unwrap_or('R');
                doc.add_command(ZplCommand::GraphicDiagonalLine {
                    width,
                    height,
                    thickness,
                    color,
                    orientation,
                });
                if !params.is_empty() {
                    let diameter = params.first().and_then(|s| s.parse().ok()).unwrap_or(0);
                    let thickness = params.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
                    let color = params.get(2).and_then(|s| s.chars().next()).unwrap_or('B');
                    doc.add_command(ZplCommand::GraphicCircle {
                        diameter,
                        thickness,
                        color,
                    });
                }
            } else if let Some(params_str) = part.strip_prefix("GD") {
                let params: Vec<&str> = params_str.split(',').collect();
                if params.len() >= 2 {
                    let width = params.first().and_then(|s| s.parse().ok()).unwrap_or(0);
                    let height = params.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
                    let thickness = params.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
                    let color = params.get(3).and_then(|s| s.chars().next()).unwrap_or('B');
                    let orientation = params.get(4).and_then(|s| s.chars().next()).unwrap_or('R');
                    doc.add_command(ZplCommand::GraphicDiagonalLine {
                        width,
                        height,
                        thickness,
                        color,
                        orientation,
                    });
                }
            }
        }

        Ok(doc)
    }

    /// Convert the document back to ZPL string
    pub fn to_zpl(&self) -> String {
        let mut result = String::new();

        for cmd in &self.commands {
            match cmd {
                ZplCommand::StartFormat => result.push_str("^XA"),
                ZplCommand::EndFormat => result.push_str("^XZ"),
                ZplCommand::FieldOrigin { x, y } => result.push_str(&format!("^FO{x},{y}")),
                ZplCommand::Font {
                    font_type,
                    height,
                    width,
                } => result.push_str(&format!("^A{font_type},{height},{width}")),
                ZplCommand::FieldData(data) => result.push_str(&format!("^FD{data}")),
                ZplCommand::FieldSeparator => result.push_str("^FS"),
                ZplCommand::GraphicBox {
                    width,
                    height,
                    thickness,
                    color,
                    rounding,
                } => result.push_str(&format!(
                    "^GB{width},{height},{thickness},{color},{rounding}"
                )),
                ZplCommand::GraphicCircle {
                    diameter,
                    thickness,
                    color,
                } => result.push_str(&format!("^GC{diameter},{thickness},{color}")),
                ZplCommand::GraphicDiagonalLine {
                    width,
                    height,
                    thickness,
                    color,
                    orientation,
                } => result.push_str(&format!(
                    "^GD{width},{height},{thickness},{color},{orientation}"
                )),
            }
        }

        result
    }
}

impl Default for ZplDocument {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]

    fn test_empty_document() {
        let doc = ZplDocument::new();

        assert_eq!(doc.commands.len(), 0);

        assert!(!doc.is_valid());
    }

    #[test]

    fn test_valid_empty_document() {
        let mut doc = ZplDocument::new();

        doc.add_command(ZplCommand::StartFormat);

        doc.add_command(ZplCommand::EndFormat);

        assert!(doc.is_valid());
    }

    #[test]

    fn test_invalid_document_no_start() {
        let mut doc = ZplDocument::new();

        doc.add_command(ZplCommand::FieldData("Test".to_string()));

        doc.add_command(ZplCommand::EndFormat);

        assert!(!doc.is_valid());
    }

    #[test]

    fn test_invalid_document_no_end() {
        let mut doc = ZplDocument::new();

        doc.add_command(ZplCommand::StartFormat);

        doc.add_command(ZplCommand::FieldData("Test".to_string()));

        assert!(!doc.is_valid());
    }

    #[test]

    fn test_field_origin_command() {
        let cmd = ZplCommand::FieldOrigin { x: 100, y: 200 };

        assert_eq!(cmd, ZplCommand::FieldOrigin { x: 100, y: 200 });
    }

    #[test]

    fn test_font_command() {
        let cmd = ZplCommand::Font {
            font_type: '0',

            height: 30,

            width: 20,
        };

        assert_eq!(
            cmd,
            ZplCommand::Font {
                font_type: '0',

                height: 30,

                width: 20
            }
        );
    }

    #[test]

    fn test_field_data_command() {
        let cmd = ZplCommand::FieldData("Hello World".to_string());

        assert_eq!(cmd, ZplCommand::FieldData("Hello World".to_string()));
    }

    #[test]

    fn test_basic_zpl_document() {
        let mut doc = ZplDocument::new();

        doc.add_command(ZplCommand::StartFormat);

        doc.add_command(ZplCommand::FieldOrigin { x: 50, y: 50 });

        doc.add_command(ZplCommand::FieldData("Test Label".to_string()));

        doc.add_command(ZplCommand::FieldSeparator);

        doc.add_command(ZplCommand::EndFormat);

        assert!(doc.is_valid());

        assert_eq!(doc.commands.len(), 5);
    }

    #[test]

    fn test_to_zpl_simple() {
        let mut doc = ZplDocument::new();

        doc.add_command(ZplCommand::StartFormat);

        doc.add_command(ZplCommand::EndFormat);

        let zpl = doc.to_zpl();

        assert_eq!(zpl, "^XA^XZ");
    }

    #[test]

    fn test_to_zpl_with_field() {
        let mut doc = ZplDocument::new();

        doc.add_command(ZplCommand::StartFormat);

        doc.add_command(ZplCommand::FieldOrigin { x: 100, y: 200 });

        doc.add_command(ZplCommand::FieldData("Hello".to_string()));

        doc.add_command(ZplCommand::FieldSeparator);

        doc.add_command(ZplCommand::EndFormat);

        let zpl = doc.to_zpl();

        assert_eq!(zpl, "^XA^FO100,200^FDHello^FS^XZ");
    }

    #[test]

    fn test_parse_simple_zpl() {
        let zpl = "^XA^XZ";

        let doc = ZplDocument::parse(zpl).unwrap();

        assert!(doc.is_valid());

        assert_eq!(doc.commands.len(), 2);

        assert_eq!(doc.commands[0], ZplCommand::StartFormat);

        assert_eq!(doc.commands[1], ZplCommand::EndFormat);
    }

    #[test]

    fn test_parse_zpl_with_field() {
        let zpl = "^XA^FO50,100^FDTest Data^FS^XZ";

        let doc = ZplDocument::parse(zpl).unwrap();

        assert!(doc.is_valid());

        assert_eq!(doc.commands.len(), 5);

        assert_eq!(doc.commands[0], ZplCommand::StartFormat);

        assert_eq!(doc.commands[1], ZplCommand::FieldOrigin { x: 50, y: 100 });

        assert_eq!(
            doc.commands[2],
            ZplCommand::FieldData("Test Data".to_string())
        );

        assert_eq!(doc.commands[3], ZplCommand::FieldSeparator);

        assert_eq!(doc.commands[4], ZplCommand::EndFormat);
    }

    #[test]

    fn test_parse_zpl_with_font() {
        let zpl = "^XA^A0,30,20^FDText^FS^XZ";

        let doc = ZplDocument::parse(zpl).unwrap();

        assert!(doc.is_valid());

        assert_eq!(doc.commands.len(), 5);

        assert_eq!(doc.commands[0], ZplCommand::StartFormat);

        assert_eq!(
            doc.commands[1],
            ZplCommand::Font {
                font_type: '0',

                height: 30,

                width: 20
            }
        );

        assert_eq!(doc.commands[2], ZplCommand::FieldData("Text".to_string()));

        assert_eq!(doc.commands[3], ZplCommand::FieldSeparator);

        assert_eq!(doc.commands[4], ZplCommand::EndFormat);
    }

    #[test]

    fn test_parse_invalid_zpl_no_start() {
        let zpl = "^FDTest^XZ";

        let result = ZplDocument::parse(zpl);

        assert!(result.is_err());

        assert_eq!(result.unwrap_err(), "ZPL must start with ^XA");
    }

    #[test]

    fn test_parse_invalid_zpl_no_end() {
        let zpl = "^XA^FDTest";

        let result = ZplDocument::parse(zpl);

        assert!(result.is_err());

        assert_eq!(result.unwrap_err(), "ZPL must end with ^XZ");
    }

    #[test]

    fn test_parse_and_regenerate() {
        let original = "^XA^FO100,200^FDHello World^FS^XZ";

        let doc = ZplDocument::parse(original).unwrap();

        let regenerated = doc.to_zpl();

        assert_eq!(original, regenerated);
    }

    #[test]

    fn test_complex_zpl_document() {
        let mut doc = ZplDocument::new();

        doc.add_command(ZplCommand::StartFormat);

        doc.add_command(ZplCommand::FieldOrigin { x: 50, y: 50 });

        doc.add_command(ZplCommand::Font {
            font_type: '0',

            height: 30,

            width: 30,
        });

        doc.add_command(ZplCommand::FieldData("Line 1".to_string()));

        doc.add_command(ZplCommand::FieldSeparator);

        doc.add_command(ZplCommand::FieldOrigin { x: 50, y: 100 });

        doc.add_command(ZplCommand::FieldData("Line 2".to_string()));

        doc.add_command(ZplCommand::FieldSeparator);

        doc.add_command(ZplCommand::EndFormat);

        assert!(doc.is_valid());

        assert_eq!(doc.commands.len(), 9);

        let zpl = doc.to_zpl();

        let parsed = ZplDocument::parse(&zpl).unwrap();

        assert_eq!(doc, parsed);
    }

    #[test]

    fn test_command_clone() {
        let cmd1 = ZplCommand::FieldData("Test".to_string());

        let cmd2 = cmd1.clone();

        assert_eq!(cmd1, cmd2);
    }

    #[test]

    fn test_document_default() {
        let doc1 = ZplDocument::default();

        let doc2 = ZplDocument::new();

        assert_eq!(doc1.commands.len(), doc2.commands.len());
    }

    #[test]

    fn test_parse_graphic_box() {
        let zpl = "^XA^FO10,20^GB100,200,3,B,5^FS^XZ";

        let doc = ZplDocument::parse(zpl).unwrap();

        assert!(doc.is_valid());

        assert_eq!(doc.commands.len(), 5);

        assert_eq!(doc.commands[1], ZplCommand::FieldOrigin { x: 10, y: 20 });

        assert_eq!(
            doc.commands[2],
            ZplCommand::GraphicBox {
                width: 100,

                height: 200,

                thickness: 3,

                color: 'B',

                rounding: 5,
            }
        );
    }

    #[test]

    fn test_to_zpl_graphic_box() {
        let mut doc = ZplDocument::new();

        doc.add_command(ZplCommand::StartFormat);

        doc.add_command(ZplCommand::FieldOrigin { x: 10, y: 20 });

        doc.add_command(ZplCommand::GraphicBox {
            width: 100,

            height: 200,

            thickness: 3,

            color: 'B',

            rounding: 5,
        });

        doc.add_command(ZplCommand::FieldSeparator);

        doc.add_command(ZplCommand::EndFormat);

        let zpl = doc.to_zpl();

        assert_eq!(zpl, "^XA^FO10,20^GB100,200,3,B,5^FS^XZ");
    }

    #[test]

    fn test_parse_graphic_circle() {
        let zpl = "^XA^FO30,40^GC150,5,W^FS^XZ";

        let doc = ZplDocument::parse(zpl).unwrap();

        assert!(doc.is_valid());

        assert_eq!(doc.commands.len(), 5);

        assert_eq!(
            doc.commands[2],
            ZplCommand::GraphicCircle {
                diameter: 150,

                thickness: 5,

                color: 'W',
            }
        );
    }

    #[test]

    fn test_to_zpl_graphic_circle() {
        let mut doc = ZplDocument::new();

        doc.add_command(ZplCommand::StartFormat);

        doc.add_command(ZplCommand::GraphicCircle {
            diameter: 200,

            thickness: 10,

            color: 'B',
        });

        doc.add_command(ZplCommand::EndFormat);

        let zpl = doc.to_zpl();

        assert_eq!(zpl, "^XA^GC200,10,B^XZ");
    }

    #[test]

    fn test_parse_graphic_diagonal_line() {
        let zpl = "^XA^FO0,0^GD200,150,4,B,L^FS^XZ";

        let doc = ZplDocument::parse(zpl).unwrap();

        assert!(doc.is_valid());

        assert_eq!(doc.commands.len(), 6); // ^XA, ^FO, ^GD, ^FS, ^XZ

        if let ZplCommand::GraphicDiagonalLine {
            width,

            height,

            thickness,

            color,

            orientation,
        } = &doc.commands[2]
        {
            assert_eq!(*width, 200);

            assert_eq!(*height, 150);

            assert_eq!(*thickness, 4);

            assert_eq!(*color, 'B');

            assert_eq!(*orientation, 'L');
        } else {
            panic!("Expected graphic diagonal line");
        }
    }

    #[test]

    fn test_to_zpl_graphic_circle_and_diagonal() {
        let mut doc = ZplDocument::new();

        doc.add_command(ZplCommand::StartFormat);

        doc.add_command(ZplCommand::GraphicCircle {
            diameter: 80,

            thickness: 3,

            color: 'B',
        });

        doc.add_command(ZplCommand::GraphicDiagonalLine {
            width: 120,

            height: 60,

            thickness: 2,

            color: 'W',

            orientation: 'L',
        });

        doc.add_command(ZplCommand::EndFormat);

        let zpl = doc.to_zpl();

        assert!(zpl.contains("^GC80,3,B"));

        assert!(zpl.contains("^GD120,60,2,W,L"));
    }

    #[test]

    fn test_to_zpl_graphic_diagonal_line() {
        let mut doc = ZplDocument::new();

        doc.add_command(ZplCommand::StartFormat);

        doc.add_command(ZplCommand::GraphicDiagonalLine {
            width: 120,

            height: 240,

            thickness: 6,

            color: 'B',

            orientation: 'R',
        });

        doc.add_command(ZplCommand::EndFormat);

        let zpl = doc.to_zpl();

        assert_eq!(zpl, "^XA^GD120,240,6,B,R^XZ");
    }

    #[test]
    fn test_parse_graphic_box_defaults() {
        let zpl = "^XA^GB^FS^XZ";
        let doc = ZplDocument::parse(zpl).unwrap();
        assert!(doc.is_valid());
    }

    #[test]
    fn test_parse_graphic_circle_defaults() {
        let zpl = "^XA^GC^FS^XZ";
        let doc = ZplDocument::parse(zpl).unwrap();
        assert!(doc.is_valid());
        // GC with empty params → defaults
        let gc_commands: Vec<_> = doc
            .commands
            .iter()
            .filter(|c| matches!(c, ZplCommand::GraphicCircle { .. }))
            .collect();
        assert!(!gc_commands.is_empty());
    }

    #[test]
    fn test_parse_field_origin_missing_coord() {
        // Single coordinate should fail to parse
        let zpl = "^XA^FO10^XZ";
        let doc = ZplDocument::parse(zpl).unwrap();
        // FO with a single coord won't match the condition and won't be added
        let fo_count = doc
            .commands
            .iter()
            .filter(|c| matches!(c, ZplCommand::FieldOrigin { .. }))
            .count();
        assert_eq!(fo_count, 0);
    }

    #[test]
    fn test_parse_font_without_comma() {
        // Font command without comma after font char
        let zpl = "^XA^A0^FDTest^FS^XZ";
        let doc = ZplDocument::parse(zpl).unwrap();
        assert!(doc.is_valid());
    }

    #[test]
    fn test_to_zpl_all_commands() {
        let mut doc = ZplDocument::new();
        doc.add_command(ZplCommand::StartFormat);
        doc.add_command(ZplCommand::FieldOrigin { x: 10, y: 20 });
        doc.add_command(ZplCommand::Font {
            font_type: '0',
            height: 30,
            width: 20,
        });
        doc.add_command(ZplCommand::FieldData("Hello".to_string()));
        doc.add_command(ZplCommand::FieldSeparator);
        doc.add_command(ZplCommand::GraphicBox {
            width: 100,
            height: 50,
            thickness: 3,
            color: 'B',
            rounding: 0,
        });
        doc.add_command(ZplCommand::GraphicCircle {
            diameter: 50,
            thickness: 2,
            color: 'B',
        });
        doc.add_command(ZplCommand::GraphicDiagonalLine {
            width: 100,
            height: 50,
            thickness: 2,
            color: 'B',
            orientation: 'R',
        });
        doc.add_command(ZplCommand::EndFormat);

        let zpl = doc.to_zpl();
        assert!(zpl.contains("^FO10,20"));
        assert!(zpl.contains("^A0,30,20"));
        assert!(zpl.contains("^FDHello"));
        assert!(zpl.contains("^FS"));
        assert!(zpl.contains("^GB100,50,3,B,0"));
        assert!(zpl.contains("^GC50,2,B"));
        assert!(zpl.contains("^GD100,50,2,B,R"));
    }

    #[test]
    fn test_zpl_command_debug() {
        let cmd = ZplCommand::StartFormat;
        let debug = format!("{:?}", cmd);
        assert!(debug.contains("StartFormat"));
    }
}
