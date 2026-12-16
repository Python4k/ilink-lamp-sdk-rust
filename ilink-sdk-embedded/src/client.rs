//! High-level iLink lamp client for embedded (blocking)

use crate::error::IlinkResult;
#[cfg(feature = "esp32")]
use crate::transport::EspBleTransport;
use crate::transport::{write_packet, BleTransport};
use ilink_protocol::{builders, Effect, LampState, Packet, RgbColor};

/// Blocking client for controlling an iLink lamp
pub struct IlinkLampBlocking<T: BleTransport> {
    transport: T,
    state: LampState,
}

impl<T: BleTransport> IlinkLampBlocking<T> {
    /// Create a new client with a transport implementation
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            state: LampState::new(),
        }
    }

    /// Get current cached state
    pub fn state(&self) -> &LampState {
        &self.state
    }

    /// Turn the lamp on
    pub fn turn_on(&mut self) -> IlinkResult<()> {
        let data = builders::turn_on().build()?;
        write_packet(&mut self.transport, &data)?;
        self.state.power = true;
        Ok(())
    }

    /// Turn the lamp off
    pub fn turn_off(&mut self) -> IlinkResult<()> {
        let data = builders::turn_off().build()?;
        write_packet(&mut self.transport, &data)?;
        self.state.power = false;
        self.state.effect = None;
        self.state.white_mode = false;
        Ok(())
    }

    /// Set RGB color (implies turning on)
    pub fn set_rgb(&mut self, r: u8, g: u8, b: u8) -> IlinkResult<()> {
        let data = builders::set_rgb(r, g, b).build()?;
        write_packet(&mut self.transport, &data)?;
        self.state.power = true;
        self.state.rgb = RgbColor::new(r, g, b);
        self.state.effect = None;
        self.state.white_mode = false;
        Ok(())
    }

    /// Set white mode
    pub fn set_white(&mut self) -> IlinkResult<()> {
        let data = builders::set_white().build()?;
        write_packet(&mut self.transport, &data)?;
        self.state.power = true;
        self.state.white_mode = true;
        self.state.effect = None;
        Ok(())
    }

    /// Set effect (rainbow or alarm)
    pub fn set_effect(&mut self, effect: Effect) -> IlinkResult<()> {
        let data = match effect {
            Effect::Rainbow => builders::set_rainbow().build()?,
            Effect::Alarm => builders::set_alarm().build()?,
        };
        write_packet(&mut self.transport, &data)?;
        self.state.power = true;
        self.state.effect = Some(effect);
        self.state.white_mode = false;
        Ok(())
    }

    /// Send a raw packet
    pub fn send_packet(&mut self, packet: &Packet) -> IlinkResult<()> {
        write_packet(&mut self.transport, packet.as_bytes())
    }

    /// Disconnect from the lamp
    pub fn disconnect(&mut self) -> IlinkResult<()> {
        self.transport.disconnect()
    }
}

#[cfg(feature = "esp32")]
impl IlinkLampBlocking<EspBleTransport> {
    /// Create a new client with ESP32 transport using a GATT characteristic
    pub fn with_esp_transport(transport: EspBleTransport) -> Self {
        Self::new(transport)
    }
}
