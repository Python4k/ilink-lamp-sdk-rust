# iLink Lamp SDK for Rust

[![CI](https://github.com/python4k/ilink-lamp-sdk-rust/workflows/CI/badge.svg)](https://github.com/python4k/ilink-lamp-sdk-rust/actions)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache-2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org)

A Rust SDK for controlling iLink smart lamps via Bluetooth Low Energy.

Supports:
- **Linux/Raspberry Pi** (async, `btleplug`) — `ilink-sdk`
- **Windows 10/11** (async, `btleplug`) — `ilink-sdk`
- **ESP32** (blocking, `esp-idf-svc`) — `ilink-sdk-embedded`

## Features

- Turn lamp on/off
- Set RGB color (any color)
- White mode
- Effects: Rainbow, Alarm
- Local state caching (write-only protocol)
- Automatic device discovery by service UUID

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
# For Linux/RPi
ilink-sdk = { git = "https://github.com/python4k/ilink-lamp-sdk-rust" }

# For ESP32
ilink-sdk-embedded = { git = "https://github.com/python4k/ilink-lamp-sdk-rust", features = ["esp32"] }
```

## Quick Start (Linux/RPi)

```rust
use ilink_sdk::IlinkLamp;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Auto-discover and connect
    let mut lamp = IlinkLamp::new().await?;
    lamp.discover_one().await?;

    // Control the lamp
    lamp.turn_on().await?;
    lamp.set_rgb(255, 100, 0).await?;  // Orange

    // Check cached state
    let state = lamp.state().await;
    println!("Lamp: {}", state);  // "RGB(255, 100, 0)"

    lamp.turn_off().await?;
    lamp.disconnect().await?;
    Ok(())
}
```

## Quick Start (Windows)

### Requirements
- Windows 10/11 with Bluetooth 4.0+ adapter
- Rust toolchain (`rustup`)

### Setup
```bash
# 1. Install Rust if not already
# https://rustup.rs/

# 2. Add to your Cargo.toml
[dependencies]
ilink-sdk = { git = "https://github.com/python4k/ilink-lamp-sdk-rust" }
tokio = { version = "1", features = ["full"] }
```

### Run
```rust
use ilink_sdk::IlinkLamp;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Auto-discover and connect
    let mut lamp = IlinkLamp::new().await?;
    lamp.discover_one().await?;

    // Control the lamp
    lamp.turn_on().await?;
    lamp.set_rgb(255, 100, 0).await?;  // Orange

    lamp.turn_off().await?;
    lamp.disconnect().await?;
    Ok(())
}
```

### Build & Run
```bash
cargo build --release --features btleplug
cargo run --release --features btleplug --example voice_assistant
```

### Windows Notes
- **No sudo needed** — Windows handles Bluetooth permissions via OS
- **Bluetooth must be enabled** in Settings → Devices → Bluetooth
- **Pairing not required** — the SDK connects directly via GATT
- **Multiple adapters** — btleplug uses the first available adapter

## Quick Start (ESP32)

```rust
use ilink_sdk_embedded::{EspBleTransport, IlinkLampBlocking};
use esp_idf_svc::ble::gatt::GattCharacteristic;

// After BLE connection and service discovery:
let write_char: GattCharacteristic = /* ... from service discovery ... */;
let transport = EspBleTransport::with_characteristic(write_char);
let mut lamp = IlinkLampBlocking::with_esp_transport(transport);

// Blocking API
lamp.turn_on()?;
lamp.set_rgb(0, 255, 0)?;  // Green
lamp.set_effect(ilink_protocol::Effect::Rainbow)?;
```

## Protocol

The SDK implements the iLink BLE protocol:
- Service UUID: `0000a032-0000-1000-8000-00805f9b34fb`
- Write Characteristic: `0000a040-0000-1000-8000-00805f9b34fb`
- Packet format: `55 AA [len] 08 [subcmd] [data...] [checksum]`
- Checksum: Two's complement of sum of bytes from length to last data byte

## Crates

| Crate | Platform | Async | BLE Backend |
|-------|----------|-------|-------------|
| `ilink-sdk` | Linux, RPi, Windows | ✅ | `btleplug` |
| `ilink-sdk-embedded` | ESP32 | ❌ | `esp-idf-svc` |
| `ilink-protocol` | All | - | Protocol only (no BLE) |

## Examples

- `cargo run --example voice_assistant --features btleplug` — Voice assistant demo (Linux, Windows)
- `cargo run --example esp32_basic --features esp32 --target xtensa-esp32-espidf` — ESP32 template

## License

Licensed under either of:
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)

at your option.