//! BLE transport abstraction for ilink-sdk

use btleplug::api::{Central, Characteristic, Manager as _, Peripheral, ScanFilter, WriteType};
use btleplug::platform::{Adapter, Manager, Peripheral as PlatformPeripheral};
use ilink_protocol::{constants, Packet};
use std::sync::Arc;
use uuid::Uuid;

use crate::error::{IlinkError, IlinkResult};

/// Represents a connected iLink device
#[derive(Clone)]
pub struct ConnectedDevice {
    /// The BLE peripheral device
    pub peripheral: Arc<PlatformPeripheral>,
    /// The write characteristic for sending commands
    pub write_char: Characteristic,
}

impl ConnectedDevice {
    /// Write a packet to the device
    pub async fn write_packet(&self, packet: &Packet) -> IlinkResult<()> {
        let data = packet.as_bytes();
        // Use WithResponse (write with response) as some iLink lamps
        // only support write-with-response, not write-without-response
        self.peripheral
            .write(&self.write_char, data, WriteType::WithResponse)
            .await
            .map_err(IlinkError::BleError)?;
        Ok(())
    }
}

/// btleplug-based transport implementation
pub struct BtleplugTransport {
    adapter: Adapter,
    connected_device: Option<ConnectedDevice>,
}

impl BtleplugTransport {
    /// Create a new transport with the default adapter
    pub async fn new() -> IlinkResult<Self> {
        let manager = Manager::new().await?;
        let adapters = manager.adapters().await?;
        let adapter = adapters
            .into_iter()
            .next()
            .ok_or(IlinkError::BleError(btleplug::Error::DeviceNotFound))?;
        Ok(Self {
            adapter,
            connected_device: None,
        })
    }

    /// Create a new transport with a specific adapter
    pub fn with_adapter(adapter: Adapter) -> Self {
        Self {
            adapter,
            connected_device: None,
        }
    }

    async fn find_write_characteristic(
        &self,
        peripheral: &PlatformPeripheral,
    ) -> IlinkResult<Characteristic> {
        let chars = peripheral.characteristics();
        let write_uuid = Uuid::parse_str(constants::WRITE_CHAR_UUID)
            .map_err(|_| IlinkError::CharacteristicNotFound("invalid UUID".into()))?;

        chars
            .into_iter()
            .find(|c| c.uuid == write_uuid)
            .ok_or_else(|| {
                IlinkError::CharacteristicNotFound("write characteristic not found".into())
            })
    }

    /// Scan for and connect to the first iLink device
    pub async fn discover_and_connect(&mut self) -> IlinkResult<ConnectedDevice> {
        // Scan for devices with the iLink service UUID
        let service_uuid = Uuid::parse_str(constants::SERVICE_UUID)
            .map_err(|_| IlinkError::CharacteristicNotFound("invalid service UUID".into()))?;

        self.adapter
            .start_scan(ScanFilter::default())
            .await
            .map_err(IlinkError::BleError)?;

        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

        let peripherals = self.adapter.peripherals().await?;
        for peripheral in peripherals {
            let props = peripheral.properties().await?;
            if let Some(props) = props {
                if props.services.contains(&service_uuid) {
                    return self.connect(peripheral).await;
                }
            }
        }

        self.adapter
            .stop_scan()
            .await
            .map_err(IlinkError::BleError)?;
        Err(IlinkError::DeviceNotFound)
    }

    /// Connect to a specific peripheral
    pub async fn connect(
        &mut self,
        peripheral: PlatformPeripheral,
    ) -> IlinkResult<ConnectedDevice> {
        if self.is_connected() {
            return Err(IlinkError::AlreadyConnected);
        }

        peripheral.connect().await.map_err(IlinkError::BleError)?;

        // Discover services
        peripheral
            .discover_services()
            .await
            .map_err(IlinkError::BleError)?;

        let write_char = self.find_write_characteristic(&peripheral).await?;

        let device = ConnectedDevice {
            peripheral: Arc::new(peripheral),
            write_char,
        };

        self.connected_device = Some(device.clone());
        Ok(device)
    }

    /// Disconnect from the device
    pub async fn disconnect(&mut self) -> IlinkResult<()> {
        if let Some(device) = self.connected_device.take() {
            device
                .peripheral
                .disconnect()
                .await
                .map_err(IlinkError::BleError)?;
        }
        Ok(())
    }

    /// Check if connected
    pub fn is_connected(&self) -> bool {
        self.connected_device.is_some()
    }
}
