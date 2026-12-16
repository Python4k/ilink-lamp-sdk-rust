//! Error types for ilink-sdk

use thiserror::Error;

/// Result type for SDK operations
pub type IlinkResult<T> = Result<T, IlinkError>;

/// Errors that can occur when using the iLink SDK
#[derive(Error, Debug)]
pub enum IlinkError {
    /// Device not connected
    #[error("device not connected")]
    NotConnected,

    /// No iLink device found during discovery
    #[error("no iLink device found")]
    DeviceNotFound,

    /// BLE operation failed
    #[error("BLE error: {0}")]
    BleError(#[from] btleplug::Error),

    /// Protocol encoding/decoding error
    #[error("protocol error: {0}")]
    ProtocolError(#[from] ilink_protocol::error::ProtocolError),

    /// Invalid response from device (unexpected data)
    #[error("invalid response: {0}")]
    InvalidResponse(String),

    /// Operation timed out
    #[error("operation timed out")]
    Timeout,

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
