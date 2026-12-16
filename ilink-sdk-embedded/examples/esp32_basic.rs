//! ESP32 Basic Example
//!
//! This example demonstrates how to use the iLink SDK on ESP32 with esp-idf-svc.
//!
//! To run this on ESP32:
//! 1. Install ESP-IDF and set up the Rust toolchain with `espup`
//! 2. Build with: `cargo build --example esp32_basic --features esp32 --target xtensa-esp32-espidf`
//! 3. Flash with: `cargo run --example esp32_basic --features esp32 --target xtensa-esp32-espidf`

#[cfg(feature = "esp32")]
use esp_idf_hal::prelude::*;
#[cfg(feature = "esp32")]
use esp_idf_svc::ble::gatt::GattCharacteristic;
#[cfg(feature = "esp32")]
use esp_idf_svc::ble::Ble;
#[cfg(feature = "esp32")]
use esp_idf_sys as _;
#[cfg(feature = "esp32")]
use ilink_sdk_embedded::{EspBleTransport, IlinkLampBlocking};

#[cfg(feature = "esp32")]
fn main() -> anyhow::Result<()> {
    // Initialize ESP-IDF
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Starting iLink ESP32 demo");

    // This is a placeholder for the actual BLE connection flow.
    // In a real application, you would:
    // 1. Initialize the BLE controller and host
    // 2. Scan for iLink devices (service UUID: 0000a032-0000-1000-8000-00805f9b34fb)
    // 3. Connect to the device
    // 4. Discover services and find the write characteristic (UUID: 0000a040-0000-1000-8000-00805f9b34fb)
    // 5. Create the transport and client

    // Example of how to use the SDK once you have a GattCharacteristic:
    /*
    let ble = Ble::new()?;
    let controller = ble.controller();
    let host = ble.host();

    // ... scan and connect ...

    let write_char: GattCharacteristic = ...; // Get from service discovery
    let transport = EspBleTransport::with_characteristic(write_char);
    let mut lamp = IlinkLampBlocking::with_esp_transport(transport);

    // Now use the lamp!
    lamp.turn_on()?;
    lamp.set_rgb(255, 100, 0)?;
    lamp.set_effect(ilink_protocol::Effect::Rainbow)?;
    */

    log::info!("ESP32 iLink SDK is ready. Implement BLE connection flow for your hardware.");
    Ok(())
}

#[cfg(not(feature = "esp32"))]
fn main() {
    println!("This example requires the 'esp32' feature.");
    println!(
        "Run with: cargo run --example esp32_basic --features esp32 --target xtensa-esp32-espidf"
    );
}
