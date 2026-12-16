//! Error types for ilink-sdk-embedded

use thiserror::Error;

/// Result type for embedded SDK operations
pub type IlinkResult<T> = Result<T, IlinkError>;

/// Errors that can occur when using the iLink embedded SDK
#[derive(Error, Debug)]
pub enum IlinkError {
    /// Device not connected
    #[error("device not connected")]
    NotConnected,

    /// BLE operation failed
    #[error("BLE error: {0}")]
    BleError(String),

    /// Protocol encoding/decoding error
    #[error("protocol error: {0}")]
    ProtocolError(#[from] ilink_protocol::error::ProtocolError),

    /// Invalid response from device
    #[error("invalid response: {0}")]
    InvalidResponse(String),

    /// Characteristic not found
    #[error("characteristic not found: {0}")]
    CharacteristicNotFound(String),

    /// Device already connected
    #[error("device already connected")]
    AlreadyConnected,

    /// Invalid parameter
    #[error("invalid parameter: {0}")]
    InvalidParameter(String),
}
