//! iLink Lamp SDK for ESP32 (blocking, esp-idf-svc)
//!
//! This crate provides a blocking API for controlling iLink smart lamps
//! via Bluetooth Low Energy using the esp-idf-svc library.

#![warn(missing_docs)]

pub mod client;
pub mod error;
pub mod transport;

pub use client::IlinkLampBlocking;
pub use error::{IlinkError, IlinkResult};
#[cfg(feature = "esp32")]
pub use transport::EspBleTransport;
pub use transport::{write_packet, BleTransport};
