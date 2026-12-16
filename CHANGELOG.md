# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial workspace setup with three crates:
  - `ilink-protocol`: Protocol encoding/decoding, checksums, types
  - `ilink-sdk`: Linux/RPi async SDK using btleplug
  - `ilink-sdk-embedded`: ESP32 blocking SDK using esp-idf-svc
- Protocol implementation matching JS reference:
  - Turn on/off
  - RGB color control
  - White mode
  - Effects: Rainbow, Alarm
- Two's complement checksum calculation
- Packet parsing with validation (header, length, command, checksum)
- Local state caching (LampState) for write-only protocol
- btleplug-based transport with auto-discovery
- ESP32 transport using esp-idf-svc GattCharacteristic
- Voice assistant example (Linux)
- ESP32 basic example template
- Unit tests for protocol and transport layers
- GitHub Actions CI workflow
- Documentation for all public APIs

## [0.1.0] - 2024-12-16

Initial release.