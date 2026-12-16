//! Command definitions for iLink protocol

use crate::error::{ProtocolError, ProtocolResult};

/// Main command types (subcommands of 0x08)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u8)]
pub enum SubCommand {
    /// Power control (0x05): data = 0x01 (on) or 0x00 (off)
    Power = 0x05,
    /// RGB color (0x02): data = R, G, B (3 bytes)
    Rgb = 0x02,
    /// White mode (0x09): data = 0x01
    White = 0x09,
    /// Effect mode (0x06): data = effect variant (1 byte)
    Effect = 0x06,
}

impl SubCommand {
    /// Try to create from raw byte
    pub fn from_byte(byte: u8) -> ProtocolResult<Self> {
        match byte {
            0x05 => Ok(SubCommand::Power),
            0x02 => Ok(SubCommand::Rgb),
            0x09 => Ok(SubCommand::White),
            0x06 => Ok(SubCommand::Effect),
            b => Err(ProtocolError::UnknownSubCommand(b)),
        }
    }

    /// Expected data length for this subcommand
    pub fn data_len(&self) -> usize {
        match self {
            SubCommand::Power => 1,
            SubCommand::Rgb => 3,
            SubCommand::White => 1,
            SubCommand::Effect => 1,
        }
    }
}

/// Power state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Power {
    /// Power on
    On = 0x01,
    /// Power off
    Off = 0x00,
}

impl Power {
    /// Get the byte representation
    pub fn as_byte(self) -> u8 {
        self as u8
    }

    /// Create from byte value
    pub fn from_byte(byte: u8) -> ProtocolResult<Self> {
        match byte {
            0x01 => Ok(Power::On),
            0x00 => Ok(Power::Off),
            _ => Err(ProtocolError::InvalidEffectLength(1)),
        }
    }
}

/// Effect types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u8)]
pub enum Effect {
    /// Rainbow color cycling effect
    Rainbow = 0x01,
    /// Alarm/alert effect
    Alarm = 0x07,
}

impl Effect {
    /// Get the byte representation
    pub fn as_byte(self) -> u8 {
        self as u8
    }

    /// Create from byte value
    pub fn from_byte(byte: u8) -> ProtocolResult<Self> {
        match byte {
            0x01 => Ok(Effect::Rainbow),
            0x07 => Ok(Effect::Alarm),
            _ => Err(ProtocolError::UnknownSubCommand(byte)),
        }
    }
}

/// RGB color (3 bytes)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RgbColor {
    /// Red component (0-255)
    pub r: u8,
    /// Green component (0-255)
    pub g: u8,
    /// Blue component (0-255)
    pub b: u8,
}

impl RgbColor {
    /// Create a new RGB color
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Pure red
    pub const RED: RgbColor = RgbColor::new(0xFF, 0x00, 0x00);
    /// Pure green
    pub const GREEN: RgbColor = RgbColor::new(0x00, 0xFF, 0x00);
    /// Pure blue
    pub const BLUE: RgbColor = RgbColor::new(0x00, 0x00, 0xFF);
    /// White
    pub const WHITE: RgbColor = RgbColor::new(0xFF, 0xFF, 0xFF);
    /// Black/off
    pub const BLACK: RgbColor = RgbColor::new(0x00, 0x00, 0x00);

    /// Get as byte array [r, g, b]
    pub fn as_bytes(&self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }

    /// Create from byte slice (must be exactly 3 bytes)
    pub fn from_bytes(bytes: &[u8]) -> ProtocolResult<Self> {
        if bytes.len() != 3 {
            return Err(ProtocolError::InvalidRgbLength(bytes.len()));
        }
        Ok(Self::new(bytes[0], bytes[1], bytes[2]))
    }
}

/// High-level command enum for building packets
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Command {
    /// Power on/off command
    Power(Power),
    /// RGB color command
    Rgb(RgbColor),
    /// White mode command
    White,
    /// Effect command
    Effect(Effect),
}

impl Command {
    /// Get the subcommand byte
    pub fn subcommand(&self) -> SubCommand {
        match self {
            Command::Power(_) => SubCommand::Power,
            Command::Rgb(_) => SubCommand::Rgb,
            Command::White => SubCommand::White,
            Command::Effect(_) => SubCommand::Effect,
        }
    }

    /// Get data bytes for this command
    pub fn data(&self) -> Vec<u8> {
        match self {
            Command::Power(p) => vec![p.as_byte()],
            Command::Rgb(c) => vec![c.r, c.g, c.b],
            Command::White => vec![0x01],
            Command::Effect(e) => vec![e.as_byte()],
        }
    }

    /// Total payload length (length byte + command + subcommand + data)
    pub fn payload_len(&self) -> u8 {
        1 + 1 + self.data().len() as u8
    }
}
