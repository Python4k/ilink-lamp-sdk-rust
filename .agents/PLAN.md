# iLink Lamp SDK — Implementation Plan

## Зависимости между задачами

```mermaid
graph TD
    A[1. Workspace + ilink-protocol] --> B[2. ilink-sdk (Linux)]
    A --> C[3. ilink-sdk-embedded (ESP32)]
    A --> F[6. FFI/multi-language]
    B --> D[4. Examples + Tests]
    C --> D
    D --> E[5. CI + Docs]
    F --> G[7. Publish packages]
```

---

## 1. Workspace + ilink-protocol (база, **независимая**)

| # | Задача | Зависит от | Как проверяется |
|---|--------|------------|-----------------|
| 1.1 | Создать Cargo workspace с 3 крейтами: `ilink-protocol`, `ilink-sdk`, `ilink-sdk-embedded` | — | `cargo build --workspace` проходит |
| 1.2 | `ilink-protocol`: структуры `Packet`, `Command`, `SubCommand`, `Effect`, `LampState` | 1.1 | Компилируется, `no_std` |
| 1.3 | `build_packet(cmd, data) -> Vec<u8>` — сборка пакета с длиной и чексуммой | 1.2 | Unit-тесты: 8 команд из SPEC кодируются в точные hex-строки |
| 1.4 | `parse_packet(bytes) -> Result<Packet>` — парсинг с валидацией | 1.2 | Unit-тесты: round-trip build→parse для всех команд |
| 1.5 | Чексумма: `fn checksum(payload: &[u8]) -> u8` — two's complement суммы | 1.2 | Unit-тесты: верификация по примерам из JS |
| 1.6 | Feature `alloc` для `Vec`/`String`, без него — только `heapless` | 1.2 | `cargo build --no-default-features` проходит |
| 1.7 | Документация pub API (`cargo doc --no-deps`) | 1.2-1.6 | `cargo doc` без warnings |

> **Независимые подзадачи (могут идти параллельно):** 1.3, 1.4, 1.5 — после 1.2

---

## 2. ilink-sdk (Linux/RPi, async, btleplug)

| # | Задача | Зависит от | Как проверяется |
|---|--------|------------|-----------------|
| 2.1 | Зависимости: `btleplug`, `tokio`, `thiserror`, `ilink-protocol` | 1.1, 1.7 | `cargo build -p ilink-sdk` |
| 2.2 | `IlinkError` enum + `From<btleplug::Error>` | 2.1 | Компилируется, ошибки конвертируются |
| 2.3 | `BleTransport` trait (async) + реализация `BtleplugTransport` | 2.1, 2.2 | Unit-тест с моком (mockall) |
| 2.4 | `IlinkLamp` struct: `discover_one()`, `connect(peripheral)` | 2.3 | Интеграционный тест (требует железо или CI с моком) |
| 2.5 | Команды: `turn_on/off()`, `set_rgb()`, `set_white()`, `set_effect()` | 2.4 | Интеграционный тест: отправка пакетов совпадает с эталоном |
| 2.6 | Кэш состояния: `state() -> &LampState`, обновление после каждой команды | 2.5 | Unit-тест: проверка полей после вызовов |
| 2.7 | Graceful disconnect: `disconnect()` + Drop impl | 2.4 | Тест: после drop соединение закрыто |
| 2.8 | Пример `examples/voice_assistant.rs` | 2.5, 2.6 | `cargo run --example voice_assistant` (требует лампу) |

> **Независимые подзадачи:** 2.2, 2.3 — после 2.1; 2.5 можно разделить на отдельные методы

---

## 3. ilink-sdk-embedded (ESP32, blocking, esp-idf-svc)

| # | Задача | Зависит от | Как проверяется |
|---|--------|------------|-----------------|
| 3.1 | Зависимости: `esp-idf-svc`, `esp-idf-hal`, `ilink-protocol` (no_std) | 1.1, 1.7 | `cargo check -p ilink-sdk-embedded --target=xtensa-esp32-espidf` |
| 3.2 | `BleTransport` trait (blocking: `fn write(&mut self, &[u8]) -> Result`) | 3.1 | Компилируется |
| 3.3 | `EspBleTransport` — реализация через `esp_idf_svc::ble::gatt::GattCharacteristic` | 3.2 | Компилируется под ESP32 target |
| 3.4 | `IlinkLampBlocking` — те же методы, но `fn` без `.await` | 3.3 | Unit-тест на хосте (мок trait) |
| 3.5 | Пример `examples/esp32_basic.rs` — минимальный скетч | 3.4 | `cargo build --example esp32_basic --target=xtensa-esp32-espidf` |
| 3.6 | Документация: как реализовать `BleTransport` под другой стек | 3.2 | `README_embedded.md` |

> **Независимые подзадачи:** 3.2, 3.3 — после 3.1; 3.4 — после 3.3

---

## 4. Examples + Tests (после 2 и 3)

| # | Задача | Зависит от | Как проверяется |
|---|--------|------------|-----------------|
| 4.1 | Интеграционные тесты `ilink-sdk` с моком btleplug (feature `mock`) | 2.5, 2.6 | `cargo test -p ilink-sdk --features mock` |
| 4.2 | Unit-тесты `ilink-sdk-embedded` с моком `BleTransport` | 3.4 | `cargo test -p ilink-sdk-embedded` |
| 4.3 | Пример `voice_assistant.rs` — полноценный демо | 2.8 | Ручной запуск с лампой |
| 4.4 | Пример `esp32_basic.rs` — сборка под ESP32 | 3.5 | CI: `cargo check --target=xtensa-esp32-espidf` |

> **Независимые:** 4.1 и 4.2 — параллельно

---

## 5. CI + Docs (финал)

| # | Задача | Зависит от | Как проверяется |
|---|--------|------------|-----------------|
| 5.1 | GitHub Actions: `cargo test`, `clippy`, `fmt --check` для workspace | 4.1, 4.2 | CI зелёный |
| 5.2 | CI: кросскомпиляция `ilink-sdk-embedded` под `xtensa-esp32-espidf` | 3.5, 4.4 | CI artefact: бинарь |
| 5.3 | `README.md` — обзор, установка, примеры для Linux и ESP32 | 1-4 | `cargo doc` + ручной просмотр |
| 5.4 | `CHANGELOG.md` — шаблон для версий | — | Файл существует |
| 5.5 | Проверка `cargo publish --dry-run` (для локального использования) | 5.1 | Без ошибок |

---

## Порядок выполнения (кратко)

```
Phase 1 (база):
  1.1 → 1.2 → [1.3, 1.4, 1.5] параллельно → 1.6 → 1.7

Phase 2 (Linux SDK):
  2.1 → [2.2, 2.3] → 2.4 → [2.5, 2.6] → 2.7 → 2.8

Phase 3 (ESP32 SDK):
  3.1 → [3.2, 3.3] → 3.4 → 3.5 → 3.6

Phase 4 (Тесты/Примеры):
  [4.1, 4.2] параллельно → [4.3, 4.4]

Phase 5 (CI/Docs):
  5.1 → 5.2 → [5.3, 5.4, 5.5]
```

---

## 6. FFI/multi-language (после 1.7, параллельно с 2-4)

| # | Задача | Зависит от | Как проверяется |
|---|--------|------------|-----------------|
| 6.1 | `ilink-protocol`: добавить `crate-type = ["rlib", "cdylib"]` + FFI функции (`extern "C"`) | 1.7 | `cargo build --lib` создаёт `.so`/`.dll`/`.dylib` |
| 6.2 | `ilink-ffi` крейт: C API (`ilink_build_*`, `ilink_free`) + `cbindgen` для `ilink.h` | 6.1 | `cbindgen` генерирует корректный `.h` |
| 6.3 | `ilink-python` крейт: `pyo3` + `maturin` конфиг | 6.1 | `maturin build --release` создаёт `.whl` |
| 6.4 | `ilink-node` крейт: `napi-rs` конфиг | 6.1 | `napi build --release` создаёт `.node` |
| 6.5 | `ilink-uniffi` крейт: `uniffi` конфиг для Swift/Kotlin/C#/Go | 6.1 | `cargo build --features uniffi` генерирует bindings |
| 6.6 | CI: сборка всех артефактов (`.so`, `.dll`, `.dylib`, `.whl`, `.node`) | 6.2-6.5 | GitHub Actions artefacts |

> **Независимые подзадачи:** 6.2-6.5 — параллельно после 6.1

---

## 7. Publish packages (после 6)

| # | Задача | Зависит от | Как проверяется |
|---|--------|------------|-----------------|
| 7.1 | `ilink-protocol` → crates.io | 6.1 | `cargo publish --dry-run` |
| 7.2 | `ilink-ffi` артефакты → GitHub Releases (`.so`, `.dll`, `.dylib`, `ilink.h`) | 6.2 | CI upload artefacts |
| 7.3 | `ilink-python` → PyPI via `maturin publish` | 6.3 | Тестовый `pip install ilink` |
| 7.4 | `ilink-node` → npm via `npm publish` | 6.4 | Тестовый `npm install ilink` |
| 7.5 | `ilink-uniffi` bindings → отдельные репозитории/пакеты | 6.5 | Проверка генерации |

---

## Порядок выполнения (кратко)

```
Phase 1 (база):
  1.1 → 1.2 → [1.3, 1.4, 1.5] параллельно → 1.6 → 1.7

Phase 2 (Linux SDK):
  2.1 → [2.2, 2.3] → 2.4 → [2.5, 2.6] → 2.7 → 2.8

Phase 3 (ESP32 SDK):
  3.1 → [3.2, 3.3] → 3.4 → 3.5 → 3.6

Phase 4 (Тесты/Примеры):
  [4.1, 4.2] параллельно → [4.3, 4.4]

Phase 5 (CI/Docs):
  5.1 → 5.2 → [5.3, 5.4, 5.5]

Phase 6 (FFI/multi-language):
  6.1 → [6.2, 6.3, 6.4, 6.5] параллельно → 6.6

Phase 7 (Publish):
  7.1 → [7.2, 7.3, 7.4, 7.5] параллельно
```

---

## Параллелизируемые блоки

| Блок | Задачи | Примечание |
|------|--------|------------|
| Protocol core | 1.3, 1.4, 1.5 | После 1.2 — чистая логика, нет I/O |
| SDK errors + transport | 2.2, 2.3 | Независимы |
| Embedded transport | 3.2, 3.3 | После 3.1 |
| Tests | 4.1, 4.2 | Разные крейты, можно в CI параллельно |
| Docs | 5.3, 5.4, 5.5 | В конце |
| FFI targets | 6.2, 6.3, 6.4, 6.5 | После 6.1 — независимые крейты |
| Publish targets | 7.2, 7.3, 7.4, 7.5 | После 7.1 — независимые пакеты |

---

## Риски и митигация

| Риск | Вероятность | Митигация |
|------|-------------|-----------|
| btleplug API изменения | Низкая | Закрепить версию в `Cargo.lock`, тесты с моком |
| esp-idf-svc не собирается на CI | Средняя | Использовать `esp-rs/esp-idf-ci` Docker образ |
| Чексумма не совпадает на железе | Низкая | Выведена из 8 примеров, все сходятся; добавить логирование пакетов |
| Нет notify — нет подтверждения команд | Известно | Документировать как write-only, кэш локальный |