//! Checksum calculation for iLink protocol
//!
//! The checksum is the two's complement of the sum of all bytes
//! from the length byte through the last data byte (excludes header and checksum itself).
//!
//! Algorithm: `checksum = 0x100 - (sum & 0xFF)`
//! Which is equivalent to: `checksum = (!sum + 1) & 0xFF`

/// Calculate the iLink protocol checksum for a payload.
///
/// The payload includes: length byte, command byte (0x08), subcommand, and all data bytes.
/// Does NOT include the header (0x55 0xAA) or the checksum byte itself.
///
/// # Examples
/// ```
/// use ilink_protocol::checksum::calculate;
/// // ON packet: 01 08 05 01 -> sum = 0x0F -> checksum = 0xF1
/// assert_eq!(calculate(&[0x01, 0x08, 0x05, 0x01]), 0xF1);
/// // OFF packet: 01 08 05 00 -> sum = 0x0E -> checksum = 0xF2
/// assert_eq!(calculate(&[0x01, 0x08, 0x05, 0x00]), 0xF2);
/// ```
pub fn calculate(payload: &[u8]) -> u8 {
    let sum: u16 = payload.iter().map(|&b| b as u16).sum();
    // Two's complement: 0x100 - (sum & 0xFF)
    ((0x100u16 - (sum & 0xFF)) & 0xFF) as u8
}

/// Verify a packet's checksum.
///
/// Returns `Ok(())` if the checksum matches, `Err((expected, actual))` otherwise.
pub fn verify(payload: &[u8], checksum: u8) -> Result<(), (u8, u8)> {
    let expected = calculate(payload);
    if expected == checksum {
        Ok(())
    } else {
        Err((expected, checksum))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_checksum_on() {
        // 55 AA 01 08 05 01 F1
        // payload: 01 08 05 01 = 0x0F -> 0x100 - 0x0F = 0xF1
        assert_eq!(calculate(&[0x01, 0x08, 0x05, 0x01]), 0xF1);
    }

    #[test]
    fn test_checksum_off() {
        // 55 AA 01 08 05 00 F2
        assert_eq!(calculate(&[0x01, 0x08, 0x05, 0x00]), 0xF2);
    }

    #[test]
    fn test_checksum_red() {
        // 55 AA 03 08 02 FF 00 00 F4
        // payload: 03 08 02 FF 00 00 = 0x10C -> 0x0C -> 0x100 - 0x0C = 0xF4
        assert_eq!(calculate(&[0x03, 0x08, 0x02, 0xFF, 0x00, 0x00]), 0xF4);
    }

    #[test]
    fn test_checksum_green() {
        // 55 AA 03 08 02 00 FF 00 F4
        assert_eq!(calculate(&[0x03, 0x08, 0x02, 0x00, 0xFF, 0x00]), 0xF4);
    }

    #[test]
    fn test_checksum_blue() {
        // 55 AA 03 08 02 00 00 FF F4
        assert_eq!(calculate(&[0x03, 0x08, 0x02, 0x00, 0x00, 0xFF]), 0xF4);
    }

    #[test]
    fn test_checksum_white() {
        // 55 AA 01 08 09 01 ED
        // payload: 01 08 09 01 = 0x13 -> 0x100 - 0x13 = 0xED
        assert_eq!(calculate(&[0x01, 0x08, 0x09, 0x01]), 0xED);
    }

    #[test]
    fn test_checksum_rainbow() {
        // 55 AA 01 08 06 01 F0
        // payload: 01 08 06 01 = 0x10 -> 0x100 - 0x10 = 0xF0
        assert_eq!(calculate(&[0x01, 0x08, 0x06, 0x01]), 0xF0);
    }

    #[test]
    fn test_checksum_alarm() {
        // 55 AA 01 08 06 07 EA
        // payload: 01 08 06 07 = 0x16 -> 0x100 - 0x16 = 0xEA
        assert_eq!(calculate(&[0x01, 0x08, 0x06, 0x07]), 0xEA);
    }

    #[test]
    fn test_verify_ok() {
        assert!(verify(&[0x01, 0x08, 0x05, 0x01], 0xF1).is_ok());
    }

    #[test]
    fn test_verify_fail() {
        assert_eq!(verify(&[0x01, 0x08, 0x05, 0x01], 0x00), Err((0xF1, 0x00)));
    }
}
