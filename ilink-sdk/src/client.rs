//! High-level iLink lamp client

use crate::error::{IlinkError, IlinkResult};
use crate::transport::{BtleplugTransport, ConnectedDevice};
use btleplug::api::Peripheral as _;
use ilink_protocol::{builders, Effect, LampState, Packet, RgbColor};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Main client for controlling an iLink lamp
pub struct IlinkLamp {
    transport: Arc<Mutex<BtleplugTransport>>,
    device: Arc<Mutex<Option<ConnectedDevice>>>,
    state: Arc<Mutex<LampState>>,
}

impl IlinkLamp {
    /// Create a new client with the default btleplug transport
    pub async fn new() -> IlinkResult<Self> {
        let transport = BtleplugTransport::new().await?;
        Ok(Self {
            transport: Arc::new(Mutex::new(transport)),
            device: Arc::new(Mutex::new(None)),
            state: Arc::new(Mutex::new(LampState::new())),
        })
    }

    /// Create a new client with a custom transport (for testing)
    #[cfg(test)]
    pub fn with_transport(transport: BtleplugTransport) -> Self {
        Self {
            transport: Arc::new(Mutex::new(transport)),
            device: Arc::new(Mutex::new(None)),
            state: Arc::new(Mutex::new(LampState::new())),
        }
    }

    /// Discover and connect to the first iLink lamp
    pub async fn discover_one(&mut self) -> IlinkResult<()> {
        let mut transport = self.transport.lock().await;
        let device = transport.discover_and_connect().await?;
        *self.device.lock().await = Some(device);
        Ok(())
    }

    /// Connect to a specific peripheral (advanced usage)
    pub async fn connect_peripheral(
        &mut self,
        peripheral: btleplug::platform::Peripheral,
    ) -> IlinkResult<()> {
        let mut transport = self.transport.lock().await;
        let device = transport.connect(peripheral).await?;
        *self.device.lock().await = Some(device);
        Ok(())
    }

    /// Disconnect from the lamp
    pub async fn disconnect(&mut self) -> IlinkResult<()> {
        let mut transport = self.transport.lock().await;
        transport.disconnect().await?;
        *self.device.lock().await = None;
        Ok(())
    }

    /// Check if connected
    pub async fn is_connected(&self) -> bool {
        let transport = self.transport.lock().await;
        transport.is_connected()
    }

    /// Get current cached state
    pub async fn state(&self) -> LampState {
        self.state.lock().await.clone()
    }

    /// Turn the lamp on
    pub async fn turn_on(&mut self) -> IlinkResult<()> {
        let packet = builders::turn_on().build()?;
        self.send_command(&packet).await?;
        self.update_state(|s| s.power = true).await;
        Ok(())
    }

    /// Turn the lamp off
    pub async fn turn_off(&mut self) -> IlinkResult<()> {
        let packet = builders::turn_off().build()?;
        self.send_command(&packet).await?;
        self.update_state(|s| {
            s.power = false;
            s.effect = None;
            s.white_mode = false;
        })
        .await;
        Ok(())
    }

    /// Set RGB color (implies turning on)
    pub async fn set_rgb(&mut self, r: u8, g: u8, b: u8) -> IlinkResult<()> {
        let packet = builders::set_rgb(r, g, b).build()?;
        self.send_command(&packet).await?;
        self.update_state(|s| {
            s.power = true;
            s.rgb = RgbColor::new(r, g, b);
            s.effect = None;
            s.white_mode = false;
        })
        .await;
        Ok(())
    }

    /// Set white mode
    pub async fn set_white(&mut self) -> IlinkResult<()> {
        let packet = builders::set_white().build()?;
        self.send_command(&packet).await?;
        self.update_state(|s| {
            s.power = true;
            s.white_mode = true;
            s.effect = None;
        })
        .await;
        Ok(())
    }

    /// Set effect (rainbow or alarm)
    pub async fn set_effect(&mut self, effect: Effect) -> IlinkResult<()> {
        let packet = match effect {
            Effect::Rainbow => builders::set_rainbow().build()?,
            Effect::Alarm => builders::set_alarm().build()?,
        };
        self.send_command(&packet).await?;
        self.update_state(|s| {
            s.power = true;
            s.effect = Some(effect);
            s.white_mode = false;
        })
        .await;
        Ok(())
    }

    /// Send a raw packet
    pub async fn send_packet(&mut self, packet: &Packet) -> IlinkResult<()> {
        let device = self.device.lock().await;
        let device = device.as_ref().ok_or(IlinkError::NotConnected)?;
        device.write_packet(packet).await
    }

    async fn send_command(&mut self, packet: &[u8]) -> IlinkResult<()> {
        let device = self.device.lock().await;
        let device = device.as_ref().ok_or(IlinkError::NotConnected)?;
        // Write raw bytes with WithResponse (matching ConnectedDevice::write_packet)
        device
            .peripheral
            .write(
                &device.write_char,
                packet,
                btleplug::api::WriteType::WithResponse,
            )
            .await
            .map_err(IlinkError::BleError)?;
        Ok(())
    }

    async fn update_state<F>(&mut self, f: F)
    where
        F: FnOnce(&mut LampState),
    {
        let mut state = self.state.lock().await;
        f(&mut state);
    }
}

impl Drop for IlinkLamp {
    fn drop(&mut self) {
        // Best effort disconnect on drop - use blocking disconnect if available
        if let Ok(mut device) = self.device.try_lock() {
            if let Some(device) = device.take() {
                // In a real implementation, we might spawn a task to disconnect
                // For now, we just drop the device which will disconnect on drop of the peripheral
                std::mem::drop(device);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_lamp_state_default() {
        let state = ilink_protocol::LampState::new();
        assert!(!state.power);
        assert_eq!(state.rgb, ilink_protocol::RgbColor::BLACK);
        assert!(state.effect.is_none());
        assert!(!state.white_mode);
    }
}
