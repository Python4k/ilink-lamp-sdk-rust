//! BLE transport abstraction for ilink-sdk-embedded (blocking)

use crate::error::IlinkResult;

/// Blocking BLE transport trait
///
/// Implement this trait for your specific BLE stack (esp-idf-svc, embassy, etc.)
pub trait BleTransport {
    /// Write data to the iLink write characteristic
    fn write(&mut self, data: &[u8]) -> IlinkResult<()>;

    /// Check if connected to a device
    fn is_connected(&self) -> bool;

    /// Disconnect from the device
    fn disconnect(&mut self) -> IlinkResult<()> {
        Ok(())
    }
}

/// Write raw bytes using the transport
pub fn write_packet<T: BleTransport>(transport: &mut T, data: &[u8]) -> IlinkResult<()> {
    transport.write(data)
}

#[cfg(feature = "esp32")]
mod esp32_impl {
    use super::*;
    use esp_idf_svc::ble::{
        gatt::{GattCharacteristic, GattService},
        uuid::Uuid,
    };
    use ilink_protocol::constants;
    use std::sync::{Arc, Mutex};

    /// ESP32 BLE transport using esp-idf-svc
    pub struct EspBleTransport {
        write_char: Option<Arc<Mutex<GattCharacteristic>>>,
        connected: bool,
    }

    impl EspBleTransport {
        /// Create a new unconnected transport
        pub fn new() -> Self {
            Self {
                write_char: None,
                connected: false,
            }
        }

        /// Initialize with a connected GATT characteristic
        pub fn with_characteristic(char: GattCharacteristic) -> Self {
            Self {
                write_char: Some(Arc::new(Mutex::new(char))),
                connected: true,
            }
        }

        /// Get the write characteristic UUID
        pub fn write_uuid() -> Uuid {
            Uuid::from_bytes_le(&constants::WRITE_CHAR_UUID.parse().unwrap()).unwrap()
        }

        /// Get the service UUID
        pub fn service_uuid() -> Uuid {
            Uuid::from_bytes_le(&constants::SERVICE_UUID.parse().unwrap()).unwrap()
        }
    }

    impl BleTransport for EspBleTransport {
        fn write(&mut self, data: &[u8]) -> IlinkResult<()> {
            if let Some(char) = &self.write_char {
                let mut char = char
                    .lock()
                    .map_err(|_| crate::error::IlinkError::BleError("mutex poisoned".into()))?;
                char.write_value(data, false).map_err(|e| {
                    crate::error::IlinkError::BleError(format!("write failed: {:?}", e))
                })?;
                Ok(())
            } else {
                Err(crate::error::IlinkError::NotConnected)
            }
        }

        fn is_connected(&self) -> bool {
            self.connected
        }

        fn disconnect(&mut self) -> IlinkResult<()> {
            self.write_char = None;
            self.connected = false;
            Ok(())
        }
    }
}

#[cfg(feature = "esp32")]
pub use esp32_impl::EspBleTransport;

#[cfg(test)]
mod tests {
    use super::*;

    /// Simple mock transport for testing
    struct TestTransport {
        connected: bool,
        last_write: Vec<u8>,
    }

    impl TestTransport {
        fn new(connected: bool) -> Self {
            Self {
                connected,
                last_write: Vec::new(),
            }
        }
    }

    impl BleTransport for TestTransport {
        fn write(&mut self, data: &[u8]) -> IlinkResult<()> {
            self.last_write = data.to_vec();
            Ok(())
        }

        fn is_connected(&self) -> bool {
            self.connected
        }
    }

    #[test]
    fn test_write_packet() {
        let mut transport = TestTransport::new(true);
        let data = vec![0x55, 0xAA, 0x01, 0x08, 0x05, 0x01, 0xF1];
        write_packet(&mut transport, &data).unwrap();
        assert_eq!(transport.last_write, data);
    }

    #[test]
    fn test_transport_is_connected() {
        let transport = TestTransport::new(false);
        assert!(!transport.is_connected());

        let transport = TestTransport::new(true);
        assert!(transport.is_connected());
    }

    #[test]
    fn test_transport_disconnect() {
        let mut transport = TestTransport::new(true);
        transport.disconnect().unwrap();
    }
}
