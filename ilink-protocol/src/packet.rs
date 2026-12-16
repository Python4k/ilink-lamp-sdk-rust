//! Packet encoding and decoding

use crate::checksum::calculate;
use crate::commands::{Command, RgbColor, SubCommand};
use crate::constants::{COMMAND, HEADER};
use crate::error::{ProtocolError, ProtocolResult};

/// Maximum payload size (length byte is u8)
pub const MAX_PAYLOAD: usize = 255;

/// Decoded iLink packet
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Packet {
    /// Raw packet bytes (including header and checksum)
    pub raw: Vec<u8>,
    /// The command
    pub command: Command,
}

impl Packet {
    /// Parse a raw packet from bytes
    pub fn parse(bytes: &[u8]) -> ProtocolResult<Self> {
        // Minimum: header(2) + len(1) + cmd(1) + subcmd(1) + checksum(1) = 6
        if bytes.len() < 6 {
            return Err(ProtocolError::TooShort(bytes.len()));
        }

        // Check header
        if bytes[0] != HEADER[0] || bytes[1] != HEADER[1] {
            return Err(ProtocolError::InvalidHeader(bytes[0], bytes[1]));
        }

        let len = bytes[2] as usize; // data length only
        let expected_total = 6 + len; // header(2) + len(1) + cmd(1) + subcmd(1) + data(len) + checksum(1)

        if bytes.len() != expected_total {
            return Err(ProtocolError::LengthMismatch {
                expected: len as u8,
                actual: bytes.len().saturating_sub(6),
            });
        }

        // Check command byte
        if bytes[3] != COMMAND {
            return Err(ProtocolError::InvalidCommand(bytes[3]));
        }

        let subcmd_byte = bytes[4];
        let subcmd = SubCommand::from_byte(subcmd_byte)?;

        // Data starts at index 5 (after header(2) + len(1) + cmd(1) + subcmd(1))
        let data_start = 5;
        let data_end = data_start + len;
        let data = &bytes[data_start..data_end];

        // Verify checksum (payload is from index 2 to data_end-1, i.e., len + cmd + subcmd + data)
        let payload_for_checksum = &bytes[2..data_end];
        let checksum = bytes[data_end];
        crate::checksum::verify(payload_for_checksum, checksum)
            .map_err(|(expected, actual)| ProtocolError::ChecksumMismatch { expected, actual })?;

        // Build command from subcommand and data
        let command = match subcmd {
            SubCommand::Power => {
                if data.len() != 1 {
                    return Err(ProtocolError::InvalidEffectLength(data.len()));
                }
                let power = if data[0] == 0x01 {
                    crate::commands::Power::On
                } else {
                    crate::commands::Power::Off
                };
                Command::Power(power)
            }
            SubCommand::Rgb => {
                let rgb = RgbColor::from_bytes(data)?;
                Command::Rgb(rgb)
            }
            SubCommand::White => {
                if data.len() != 1 || data[0] != 0x01 {
                    return Err(ProtocolError::InvalidEffectLength(data.len()));
                }
                Command::White
            }
            SubCommand::Effect => {
                if data.len() != 1 {
                    return Err(ProtocolError::InvalidEffectLength(data.len()));
                }
                let effect = crate::commands::Effect::from_byte(data[0])?;
                Command::Effect(effect)
            }
        };

        Ok(Self {
            raw: bytes.to_vec(),
            command,
        })
    }

    /// Get the raw bytes
    pub fn as_bytes(&self) -> &[u8] {
        &self.raw
    }
}

/// Builder for creating iLink packets
pub struct PacketBuilder {
    command: Command,
}

impl PacketBuilder {
    /// Create a new packet builder
    pub fn new(command: Command) -> Self {
        Self { command }
    }

    /// Build the complete packet as bytes
    pub fn build(&self) -> ProtocolResult<Vec<u8>> {
        let data = self.command.data();
        // Length byte = data length only (not including command + subcommand)
        let len_byte = data.len();

        if len_byte > MAX_PAYLOAD {
            return Err(ProtocolError::PayloadTooLarge(len_byte));
        }

        let mut packet = Vec::with_capacity(4 + len_byte + 1); // header + len + cmd + subcmd + data + checksum

        // Header
        packet.extend_from_slice(&HEADER);
        // Length (data length only)
        packet.push(len_byte as u8);
        // Command
        packet.push(COMMAND);
        // Subcommand
        packet.push(self.command.subcommand() as u8);
        // Data
        packet.extend_from_slice(&data);

        // Checksum (calculated from len byte onwards)
        let checksum_start = 2; // index of length byte
        let checksum = calculate(&packet[checksum_start..]);
        packet.push(checksum);

        Ok(packet)
    }
}

/// Convenience functions for common commands
pub mod builders {
    use super::*;

    /// Build a "turn on" packet
    pub fn turn_on() -> PacketBuilder {
        PacketBuilder::new(Command::Power(crate::commands::Power::On))
    }

    /// Build a "turn off" packet
    pub fn turn_off() -> PacketBuilder {
        PacketBuilder::new(Command::Power(crate::commands::Power::Off))
    }

    /// Build an RGB color packet
    pub fn set_rgb(r: u8, g: u8, b: u8) -> PacketBuilder {
        PacketBuilder::new(Command::Rgb(RgbColor::new(r, g, b)))
    }

    /// Build a "white mode" packet
    pub fn set_white() -> PacketBuilder {
        PacketBuilder::new(Command::White)
    }

    /// Build a "rainbow effect" packet
    pub fn set_rainbow() -> PacketBuilder {
        PacketBuilder::new(Command::Effect(crate::commands::Effect::Rainbow))
    }

    /// Build an "alarm effect" packet
    pub fn set_alarm() -> PacketBuilder {
        PacketBuilder::new(Command::Effect(crate::commands::Effect::Alarm))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::builders::*;
    use hex_literal::hex;

    #[test]
    fn test_build_turn_on() {
        let packet = turn_on().build().unwrap();
        assert_eq!(packet, hex!("55 AA 01 08 05 01 F1"));
    }

    #[test]
    fn test_build_turn_off() {
        let packet = turn_off().build().unwrap();
        assert_eq!(packet, hex!("55 AA 01 08 05 00 F2"));
    }

    #[test]
    fn test_build_red() {
        let packet = set_rgb(0xFF, 0x00, 0x00).build().unwrap();
        assert_eq!(packet, hex!("55 AA 03 08 02 FF 00 00 F4"));
    }

    #[test]
    fn test_build_green() {
        let packet = set_rgb(0x00, 0xFF, 0x00).build().unwrap();
        assert_eq!(packet, hex!("55 AA 03 08 02 00 FF 00 F4"));
    }

    #[test]
    fn test_build_blue() {
        let packet = set_rgb(0x00, 0x00, 0xFF).build().unwrap();
        assert_eq!(packet, hex!("55 AA 03 08 02 00 00 FF F4"));
    }

    #[test]
    fn test_build_white() {
        let packet = set_white().build().unwrap();
        assert_eq!(packet, hex!("55 AA 01 08 09 01 ED"));
    }

    #[test]
    fn test_build_rainbow() {
        let packet = set_rainbow().build().unwrap();
        assert_eq!(packet, hex!("55 AA 01 08 06 01 F0"));
    }

    #[test]
    fn test_build_alarm() {
        let packet = set_alarm().build().unwrap();
        assert_eq!(packet, hex!("55 AA 01 08 06 07 EA"));
    }

    #[test]
    fn test_parse_turn_on() {
        let bytes = hex!("55 AA 01 08 05 01 F1");
        let packet = Packet::parse(&bytes).unwrap();
        assert_eq!(packet.command, Command::Power(crate::commands::Power::On));
    }

    #[test]
    fn test_parse_red() {
        let bytes = hex!("55 AA 03 08 02 FF 00 00 F4");
        let packet = Packet::parse(&bytes).unwrap();
        match packet.command {
            Command::Rgb(c) => assert_eq!(c, RgbColor::RED),
            _ => panic!("expected RGB command"),
        }
    }

    #[test]
    fn test_round_trip() {
        let original = set_rgb(0x12, 0x34, 0x56).build().unwrap();
        let parsed = Packet::parse(&original).unwrap();
        let rebuilt = PacketBuilder::new(parsed.command).build().unwrap();
        assert_eq!(original, rebuilt);
    }

    #[test]
    fn test_parse_invalid_header() {
        let bytes = hex!("00 AA 01 08 05 01 F1");
        assert!(matches!(
            Packet::parse(&bytes),
            Err(ProtocolError::InvalidHeader(0x00, 0xAA))
        ));
    }

    #[test]
    fn test_parse_invalid_checksum() {
        let bytes = hex!("55 AA 01 08 05 01 00"); // wrong checksum
        assert!(matches!(
            Packet::parse(&bytes),
            Err(ProtocolError::ChecksumMismatch {
                expected: 0xF1,
                actual: 0x00
            })
        ));
    }
}
