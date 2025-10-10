//! ZPL command parsers.
//!
//! Each module implements a specific ZPL command handler that conforms to the
//! `CommandHandler` trait defined in the parent parser module.

pub mod barcode_aztec;
pub mod barcode_code128;
pub mod barcode_code39;
pub mod barcode_datamatrix;
pub mod barcode_field_default;
pub mod barcode_interleaved2of5;
pub mod barcode_maxicode;
pub mod barcode_pdf417;
pub mod barcode_qr;
pub mod change_international;
pub mod download_graphics;
pub mod field_block;
pub mod field_data;
pub mod field_origin;
pub mod field_separator;
pub mod font;
pub mod graphic_box;
pub mod graphic_circle;
pub mod graphic_diagonal_line;
pub mod graphic_field;
pub mod graphic_symbol;
pub mod image_load;
pub mod label_home;
pub mod label_length;
pub mod media_tracking;
pub mod media_type;
pub mod print_mode;
pub mod print_orientation;
pub mod print_width;
pub mod recall_graphics;

pub use barcode_aztec::AztecHandler;
pub use barcode_code39::Code39Handler;
pub use barcode_code128::Code128Handler;
pub use barcode_datamatrix::DataMatrixHandler;
pub use barcode_field_default::BarcodeFieldDefaultHandler;
pub use barcode_interleaved2of5::Interleaved2of5Handler;
pub use barcode_maxicode::MaxicodeHandler;
pub use barcode_pdf417::Pdf417Handler;
pub use barcode_qr::QrCodeHandler;
pub use change_international::ChangeInternationalHandler;
pub use download_graphics::DownloadGraphicsHandler;
pub use field_block::FieldBlockHandler;
pub use field_data::FieldDataHandler;
pub use field_origin::FieldOriginHandler;
pub use field_separator::FieldSeparatorHandler;
pub use font::FontHandler;
pub use graphic_box::GraphicBoxHandler;
pub use graphic_circle::GraphicCircleHandler;
pub use graphic_diagonal_line::GraphicDiagonalLineHandler;
pub use graphic_field::GraphicFieldHandler;
pub use graphic_symbol::GraphicSymbolHandler;
pub use image_load::ImageLoadHandler;
pub use label_home::LabelHomeHandler;
pub use label_length::LabelLengthHandler;
pub use media_tracking::MediaTrackingParser;
pub use media_type::MediaTypeParser;
pub use print_mode::PrintModeHandler;
pub use print_orientation::PrintOrientationParser;
pub use print_width::PrintWidthHandler;
pub use recall_graphics::RecallGraphicsHandler;
