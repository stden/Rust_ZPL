//! ^MN (Media Tracking) command parser.
//!
//! Syntax: `^MNa[,b]`
//! - `a` selects the sensing mode (continuous, web, mark, auto).
//! - optional `b` is the mark distance in dots.

use crate::PrinterState;
use crate::elements::MediaTracking;
use crate::parser::{CommandHandler, CommandOutput, ParserError};

#[derive(Debug, Default)]
pub struct MediaTrackingParser;

impl CommandHandler for MediaTrackingParser {
    fn can_parse(&self, command: &str) -> bool {
        command.starts_with("^MN") || command.starts_with("^Mn")
    }

    fn is_pre_label_allowed(&self) -> bool {
        true
    }

    fn parse(&self, command: &str, state: &mut PrinterState) -> Result<CommandOutput, ParserError> {
        let params = command[3..].trim();
        let (mode_raw, distance_raw) = if let Some((mode, distance)) = params.split_once(',') {
            (mode.trim(), distance.trim())
        } else {
            (params, "")
        };

        let tracking_mode = if mode_raw.is_empty() {
            MediaTracking::Continuous
        } else {
            MediaTracking::from_zpl(mode_raw)
                .ok_or_else(|| ParserError::InvalidCommand(command.to_string()))?
        };

        let mark_distance = if distance_raw.is_empty() {
            None
        } else {
            Some(
                distance_raw
                    .parse::<u32>()
                    .map_err(|_| ParserError::InvalidCommand(command.to_string()))?,
            )
        };

        if let Some(distance) = mark_distance {
            state.mark_sensing_distance = Some(distance);
        }

        state.media_tracking = Some(tracking_mode);
        Ok(CommandOutput::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_continuous_by_default() {
        let parser = MediaTrackingParser;
        let mut state = PrinterState::default();

        parser.parse("^MN", &mut state).unwrap();
        assert_eq!(state.media_tracking, Some(MediaTracking::Continuous));
    }

    #[test]
    fn parses_web_mode() {
        let parser = MediaTrackingParser;
        let mut state = PrinterState::default();

        parser.parse("^MNY", &mut state).unwrap();
        assert_eq!(state.media_tracking, Some(MediaTracking::WebSensing));
    }

    #[test]
    fn parses_mark_mode_with_distance() {
        let parser = MediaTrackingParser;
        let mut state = PrinterState::default();

        parser.parse("^MNM,10", &mut state).unwrap();
        assert_eq!(state.media_tracking, Some(MediaTracking::MarkSensing));
        assert_eq!(state.mark_sensing_distance, Some(10));
    }

    #[test]
    fn parses_auto_mode() {
        let parser = MediaTrackingParser;
        let mut state = PrinterState::default();

        parser.parse("^MNA", &mut state).unwrap();
        assert_eq!(state.media_tracking, Some(MediaTracking::Auto));
    }

    #[test]
    fn accepts_long_form_keyword() {
        let parser = MediaTrackingParser;
        let mut state = PrinterState::default();

        parser.parse("^MNcontinuous", &mut state).unwrap();
        assert_eq!(state.media_tracking, Some(MediaTracking::Continuous));
    }

    #[test]
    fn rejects_unknown_mode() {
        let parser = MediaTrackingParser;
        let mut state = PrinterState::default();

        let err = parser.parse("^MNX", &mut state).unwrap_err();
        assert!(matches!(err, ParserError::InvalidCommand(_)));
    }

    #[test]
    fn rejects_invalid_distance() {
        let parser = MediaTrackingParser;
        let mut state = PrinterState::default();

        let err = parser.parse("^MNY,abc", &mut state).unwrap_err();
        assert!(matches!(err, ParserError::InvalidCommand(_)));
    }

    #[test]
    fn can_parse_helpers() {
        let parser = MediaTrackingParser;
        assert!(parser.can_parse("^MN"));
        assert!(parser.can_parse("^MNY"));
        assert!(parser.can_parse("^MnM"));
        assert!(!parser.can_parse("^MT"));
    }

    #[test]
    fn is_pre_label_allowed() {
        let parser = MediaTrackingParser;
        assert!(parser.is_pre_label_allowed());
    }
}
