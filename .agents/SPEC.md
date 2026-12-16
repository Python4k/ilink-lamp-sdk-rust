# iLink Lamp SDK — Specification

## Обзор
Rust SDK для управления лампами iLink через Bluetooth Low Energy.
Два крейта:
- `ilink-sdk` — для Linux/RPi (std, async, btleplug)
- `ilink-sdk-embedded` — для ESP32 (std через esp-idf-svc, blocking)
- Общий крейт `ilink-protocol` (no_std) — кодирование/декодирование пакетов, чексуммы

---

## Функциональные требования

### Команды управления (write-only, как в JS-примере)
| Функция | Метод SDK | Пакет (hex) | Описание |
|---------|-----------|-------------|----------|
| Включить | `turn_on()` | `55 AA 01 08 05 01 F1` | Лампа вкл |
| Выключить | `turn_off()` | `55 AA 01 08 05 00 F2` | Лампа выкл |
| Красный | `set_rgb(255,0,0)` | `55 AA 03 08 02 FF 00 00 F4` | RGB цвет |
| Зелёный | `set_rgb(0,255,0)` | `55 AA 03 08 02 00 FF 00 F4` | RGB цвет |
| Синий | `set_rgb(0,0,255)` | `55 AA 03 08 02 00 00 FF F4` | RGB цвет |
| Белый | `set_white()` | `55 AA 01 08 09 01 ED` | Режим белого |
| Радуга | `set_effect(Effect::Rainbow)` | `55 AA 01 08 06 01 F0` | Эффект радуга |
| Аларм | `set_effect(Effect::Alarm)` | `55 AA 01 08 06 07 EA` | Эффект аларм |

### Дополнительные функции
- **Автопоиск устройства** — сканирование по Service UUID `0000a032-0000-1000-8000-00805f9b34fb`, подключение к первому найденному
- **Кэш состояния** — локальное хранение последнего известного состояния (on/off, rgb, effect) без BLE-запросов
- **Отключение** — корректное закрытие соединения

---

## Нефункциональные требования

### Платформы
| Крейт | Платформа | BLE бэкенд | Async/Blocking |
|-------|-----------|------------|----------------|
| `ilink-sdk` | Linux, RPi, Windows (x86_64, aarch64, armv7) | btleplug | async (Tokio) |
| `ilink-sdk-embedded` | ESP32 (esp-idf) | esp-idf-svc (NimBLE) | blocking |

### FFI / Multi-language support (планируется)
| Крейт | Язык | Инструмент | Артефакт |
|---------|------|------------|----------|
| `ilink-ffi` | C/C++ | `cbindgen` | `.so`/`.dll`/`.dylib` + `ilink.h` |
| `ilink-python` | Python | `pyo3` + `maturin` | `.whl` (manylinux/macos/windows) |
| `ilink-node` | Node.js | `napi-rs` | `.node` (native addon) |
| `ilink-uniffi` | Swift, Kotlin, C#, Go | `uniffi` | bindings + `.so`/`.dll`/`.dylib` |

### Протокол
- Заголовок: `0x55 0xAA`
- Команда: `0x08` (фиксирован)
- Длина: 1 байт (payload без заголовка и чексуммы)
- Чексумма: two's complement суммы байтов от `len` до последнего data (`0x100 - (sum & 0xFF)`)
- Write characteristic: `0000a040-0000-1000-8000-00805f9b34fb`
- **Нет notify/read** — write-only

### Ошибки (`thiserror`)
- `NotConnected` — устройство не подключено
- `DeviceNotFound` — сканирование не нашло лампу
- `BleError(btleplug::Error)` — ошибки BLE стека
- `InvalidResponse` — неожиданный ответ (если добавим read)
- `ProtocolError` — ошибка кодирования пакета

### API дизайн (ilink-sdk)
```rust
// Простое использование в голосовом ассистенте
let mut lamp = IlinkLamp::discover_one().await?;  // автопоиск + подключение
lamp.turn_on().await?;
lamp.set_rgb(255, 100, 0).await?;
let state = lamp.state();  // мгновенно, из кэша
```

### MSRV и публикация
- MSRV: stable (текущий)
- Публикация: **только локально / git dependency** (не на crates.io)

---

## Критерии готовности (Definition of Done)

### ilink-protocol (общий крейт)
- [ ] Структуры пакетов: `Packet`, `Command`, `SubCommand`, `Effect`
- [ ] Функция `build_packet(cmd, data) -> Vec<u8>` — корректно считает длину и чексумму
- [ ] Функция `parse_packet(bytes) -> Result<Packet>` — валидирует заголовок, длину, чексумму
- [ ] Unit-тесты: все 8 команд из примера кодируются/декодируются верно
- [ ] `no_std` + `alloc` optional feature
- [ ] Документация pub API

### ilink-sdk (Linux/RPi)
- [ ] `IlinkLamp::discover_one()` — находит и подключается к первому устройству с нужным Service UUID
- [ ] `IlinkLamp::connect(peripheral)` — подключение к известному перффериалу
- [ ] Методы: `turn_on()`, `turn_off()`, `set_rgb(r,g,b)`, `set_white()`, `set_effect(effect)`
- [ ] Кэш состояния: `state() -> LampState` (поле `power: bool`, `rgb: (u8,u8,u8)`, `effect: Option<Effect>`)
- [ ] Ошибки через `IlinkError` (thiserror)
- [ ] Интеграционный тест с моком btleplug (или флаг `mock` для CI)
- [ ] Пример `examples/voice_assistant.rs` — демо для голосового ассистента

### ilink-sdk-embedded (ESP32)
- [ ] Тот же набор функций, но **blocking** (`fn turn_on(&mut self) -> Result`)
- [ ] Trait `BleTransport` (blocking write) — пользователь реализует под свой стек
- [ ] Реализация `EspBleTransport` для `esp-idf-svc` (GATT write)
- [ ] Пример `examples/esp32_basic.rs` — минимальный скетч для ESP32
- [ ] Компиляция под `xtensa-esp32-espidf` (проверка `cargo check --target=...`)

### FFI / Multi-language (Phase 6)
- [ ] `ilink-protocol`: `crate-type = ["rlib", "cdylib"]` + FFI функции (`extern "C"`)
- [ ] `ilink-ffi` крейт: C API (`ilink_build_*`, `ilink_free`) + `cbindgen` → `ilink.h`
- [ ] `ilink-python` крейт: `pyo3` + `maturin` → `.whl`
- [ ] `ilink-node` крейт: `napi-rs` → `.node`
- [ ] `ilink-uniffi` крейт: `uniffi` → bindings для Swift/Kotlin/C#/Go
- [ ] CI: сборка артефактов для Linux/macOS/Windows (`.so`, `.dll`, `.dylib`, `.whl`, `.node`)

### Общее
- [ ] Cargo workspace с тремя крейтами (+ FFI крейты в будущем)
- [ ] `README.md` с инструкциями для Linux, Windows, ESP32
- [ ] `CHANGELOG.md`
- [ ] CI: `cargo test`, `cargo clippy`, `cargo fmt --check` для всех крейтов