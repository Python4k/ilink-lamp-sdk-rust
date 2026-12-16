//! iLink Lamp SDK for Linux/RPi (async, btleplug)
//!
//! This crate provides an async API for controlling iLink smart lamps
//! via Bluetooth Low Energy using the btleplug library.

#![warn(missing_docs)]

pub mod client;
pub mod error;
pub mod transport;

pub use client::IlinkLamp;
pub use error::{IlinkError, IlinkResult};
