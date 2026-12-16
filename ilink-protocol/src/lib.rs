//! iLink Smart Lamp Protocol
//!
//! This crate provides packet encoding/decoding for the iLink BLE protocol.

#![warn(missing_docs)]
#![warn(clippy::all)]

pub mod checksum;
pub mod commands;
pub mod error;
pub mod packet;
pub mod state;

pub use commands::{Command, Effect, RgbColor, SubCommand};
pub use error::{ProtocolError, ProtocolResult};
pub use packet::{Packet, PacketBuilder, builders};
pub use state::LampState;

/// Protocol constants
pub mod constants {
    /// Packet header bytes: 0x55, 0xAA
    pub const HEADER: [u8; 2] = [0x55, 0xAA];
    /// Command byte (always 0x08 for lamp control)
    pub const COMMAND: u8 = 0x08;
    /// Service UUID: 0000a032-0000-1000-8000-00805f9b34fb
    pub const SERVICE_UUID: &str = "0000a032-0000-1000-8000-00805f9b34fb";
    /// Write characteristic UUID: 0000a040-0000-1000-8000-00805f9b34fb
    pub const WRITE_CHAR_UUID: &str = "0000a040-0000-1000-8000-00805f9b34fb";
}
