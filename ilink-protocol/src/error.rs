//! Protocol errors

use thiserror::Error;

/// Result type for protocol operations
pub type ProtocolResult<T> = Result<T, ProtocolError>;

/// Errors that can occur during protocol encoding/decoding
#[derive(Error, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ProtocolError {
    /// Invalid packet header (expected 0x55 0xAA)
    #[error("invalid header: expected 0x55 0xAA, got {0:02X} {1:02X}")]
    InvalidHeader(u8, u8),

    /// Packet too short to contain header + length + command + checksum
    #[error("packet too short: {0} bytes, minimum 5")]
    TooShort(usize),

    /// Length byte doesn't match actual payload length
    #[error("length mismatch: header says {expected}, payload has {actual}")]
    LengthMismatch {
        /// Expected length from header
        expected: u8,
        /// Actual payload length
        actual: usize,
    },

    /// Invalid command byte (expected 0x08)
    #[error("invalid command: expected 0x08, got {0:02X}")]
    InvalidCommand(u8),

    /// Unknown sub-command
    #[error("unknown sub-command: 0x{0:02X}")]
    UnknownSubCommand(u8),

    /// Checksum verification failed
    #[error("checksum mismatch: expected 0x{expected:02X}, got 0x{actual:02X}")]
    ChecksumMismatch {
        /// Expected checksum value
        expected: u8,
        /// Actual checksum value
        actual: u8,
    },

    /// Invalid RGB data (wrong length for subcommand 0x02)
    #[error("invalid RGB data length: expected 3, got {0}")]
    InvalidRgbLength(usize),

    /// Invalid effect data (wrong length for subcommand 0x06)
    #[error("invalid effect data length: expected 1, got {0}")]
    InvalidEffectLength(usize),

    /// Buffer too small for encoding
    #[error("buffer too small: need {needed}, have {available}")]
    BufferTooSmall {
        /// Required buffer size
        needed: usize,
        /// Available buffer size
        available: usize,
    },

    /// Payload too large for single packet (max 255 bytes)
    #[error("payload too large: {0} bytes, max 255")]
    PayloadTooLarge(usize),
}
