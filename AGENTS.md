# AGENTS.md — Instructions for AI Agents

## Project Commands

### Build
```bash
# All crates
cargo build --workspace

# Specific crate
cargo build -p ilink-protocol
cargo build -p ilink-sdk
cargo build -p ilink-sdk-embedded --target xtensa-esp32-espidf

# FFI crates (Phase 6)
cargo build -p ilink-ffi        # cdylib: .so/.dll/.dylib
cargo build -p ilink-python     # maturin build
cargo build -p ilink-node       # napi build
cargo build -p ilink-uniffi     # uniffi bindings
```

### FFI Build (Phase 6)
```bash
# C FFI
cbindgen --crate ilink-ffi --output include/ilink.h

# Python wheel
cd ilink-python && maturin build --release -o ../dist

# Node.js native addon
cd ilink-node && napi build --release

# Uniffi bindings (Swift/Kotlin/C#/Go)
cd ilink-uniffi && cargo build --features uniffi
```

### Test
```bash
# All tests
cargo test --workspace

# Unit tests only (no hardware)
cargo test -p ilink-protocol
cargo test -p ilink-sdk --lib
cargo test -p ilink-sdk-embedded --lib

# With mock feature (CI-friendly)
cargo test -p ilink-sdk --features mock
```

### Check / Lint
```bash
cargo check --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --check --workspace
```

### Documentation
```bash
cargo doc --workspace --no-deps
```

### ESP32 Cross-compile
```bash
# Requires espup/esp-idf environment
cargo build -p ilink-sdk-embedded --target xtensa-esp32-espidf
```

---

## Forbidden Without Explicit User Consent

| Action | Requires Consent |
|--------|------------------|
| Publishing to crates.io | ✅ Yes |
| Adding new external dependencies | ✅ Yes |
| Changing MSRV | ✅ Yes |
| Modifying public API signatures | ✅ Yes |
| Creating new crates / workspace members | ✅ Yes |
| Force-pushing to git | ✅ Yes |
| Deleting or renaming files in `.agents/` | ✅ Yes |
| Changing protocol implementation (checksum, packet format) | ✅ Yes |

---

## Required After Each Task

1. **Update `.agents/PROGRESS.md`** — mark task ✅ Done, add notes if any
2. **Commit** with message format: `<phase>.<task>: <short description>`
   - Example: `1.3: implement build_packet with checksum`
3. **Read SPEC.md, PLAN.md, PROGRESS.md** before starting next task

---

## Session Startup

```bash
# 1. Read context
cat .agents/SPEC.md
cat .agents/PLAN.md
cat .agents/PROGRESS.md

# 2. Continue from "Next task" in PROGRESS.md
```

---

## Project Structure

```
ilink-lamp-sdk-rust/
├── .agents/
│   ├── SPEC.md       # What to build
│   ├── PLAN.md       # Task order & deps
│   └── PROGRESS.md   # Task completion log
├── ilink-protocol/   # no_std protocol crate
├── ilink-sdk/        # Linux/RPi async (btleplug)
├── ilink-sdk-embedded/ # ESP32 blocking (esp-idf-svc)
├── Cargo.toml        # Workspace root
├── AGENTS.md         # This file
└── README.md         # User-facing docs (later)
```