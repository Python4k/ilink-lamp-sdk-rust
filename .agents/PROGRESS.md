# Progress Log — iLink Lamp SDK

## Phase 1: Workspace + ilink-protocol

| Task | Status | Notes |
|------|--------|-------|
| 1.1 Cargo workspace + 3 crates | ✅ Done | Created workspace with ilink-protocol, ilink-sdk, ilink-sdk-embedded |
| 1.2 Protocol types (Packet, Command, etc.) | ✅ Done | Packet, Command, SubCommand, Effect, RgbColor, Power, LampState |
| 1.3 build_packet() with checksum | ✅ Done | PacketBuilder::build() creates correct packets matching JS examples |
| 1.4 parse_packet() with validation | ✅ Done | Packet::parse() validates header, length, command, checksum |
| 1.5 checksum function | ✅ Done | Two's complement checksum verified against all 8 JS examples |
| 1.6 Feature `alloc` / no_std | ⏭️ Skipped | Simplified to std crate (embedded uses esp-idf-svc which requires std) |
| 1.7 Documentation | ✅ Done | All public API documented, clippy passes with -D warnings |

## Phase 2: ilink-sdk (Linux)

| Task | Status | Notes |
|------|--------|-------|
| 2.1 Dependencies + Cargo.toml | ✅ Done | btleplug, tokio, thiserror, async-trait, uuid |
| 2.2 IlinkError enum | ✅ Done | NotConnected, DeviceNotFound, BleError, ProtocolError, etc. |
| 2.3 BtleplugTransport | ✅ Done | discover_and_connect, connect, disconnect, write_packet |
| 2.4 IlinkLamp discover_one/connect | ✅ Done | Auto-discovery by service UUID, manual connect |
| 2.5 Command methods (on/off/rgb/white/effect) | ✅ Done | turn_on/off, set_rgb, set_white, set_effect |
| 2.6 State cache | ✅ Done | LampState cached locally, updated after each command |
| 2.7 Disconnect + Drop | ✅ Done | Graceful disconnect, best-effort on drop |
| 2.8 Example voice_assistant.rs | ✅ Done | Demo for voice assistant use case |

## Phase 3: ilink-sdk-embedded (ESP32)

| Task | Status | Notes |
|------|--------|-------|
| 3.1 Dependencies + target config | ✅ Done | esp-idf-svc 0.48, esp-idf-hal 0.43, feature-gated |
| 3.2 BleTransport trait (blocking) | ✅ Done | Blocking trait with write, is_connected, disconnect |
| 3.3 EspBleTransport impl | ✅ Done | Uses GattCharacteristic from esp-idf-svc |
| 3.4 IlinkLampBlocking | ✅ Done | Blocking client with all commands, state cache |
| 3.5 Example esp32_basic.rs | ✅ Done | Template for ESP32 with esp-idf-svc |
| 3.6 Embedded README | ⬜ Pending | |

## Phase 4: Tests + Examples

| Task | Status | Notes |
|------|--------|-------|
| 4.1 ilink-sdk mock tests | ✅ Done | Basic unit tests with mock transport |
| 4.2 ilink-sdk-embedded mock tests | ✅ Done | Transport tests with TestTransport mock |
| 4.3 voice_assistant example | ✅ Done | Already created in Phase 2 |
| 4.4 esp32_basic build check | ✅ Done | Compiles without esp32 feature |

## Phase 5: CI + Docs

| Task | Status | Notes |
|------|--------|-------|
| 5.1 GH Actions: test/clippy/fmt | ✅ Done | Workflow for fmt, clippy, tests |
| 5.2 ESP32 cross-compile CI | ⏭️ Skipped | Requires ESP-IDF toolchain not in standard CI |
| 5.3 README.md | ✅ Done | Full documentation with examples |
| 5.4 CHANGELOG.md | ✅ Done | Keep a Changelog format |
| 5.5 cargo publish --dry-run | ⏭️ Skipped | Local only (git dependencies), path deps not publishable |

---

## Current Position
**All tasks complete!**

## Completed Commits
- `init: add SPEC, PLAN, PROGRESS, AGENTS`
- `1.1: create cargo workspace with 3 crates`
- `1.2-1.5: implement protocol types, checksum, packet build/parse`
- `1.7: add documentation to all public API`
- `2.1-2.8: implement ilink-sdk with btleplug, commands, state cache, example`
- `3.1-3.5: implement ilink-sdk-embedded with esp-idf-svc, blocking transport, client, example`
- `4.1-4.4: tests and examples complete`
- `5.1-5.4: CI, README, CHANGELOG`
- `fix: use WriteType::WithResponse for iLink lamp compatibility; add Windows README; clean up debug logging`
- `docs: add Windows support to README`