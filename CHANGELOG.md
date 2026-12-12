# Changelog

Follows [Keep a Changelog](https://keepachangelog.com/) and [Semantic Versioning](https://semver.org/). Pre-1.0: minor versions may break APIs.

## [0.1.1] - 2026-12-12

### Added
- NU-53 (nRF5340, application core) and NU-95 (nRF9151, CPU and GPIO) are supported and compile-verified; both were previously blocked because their MCU was not found. The MCU names and pin tables are on their module pages.
- NU-72 is reclassified as an nRF7002 Wi-Fi companion IC module, not an MCU target.
- `nucode-boards`: `Family::Nrf53` and `Family::Nrf91`.

## [0.1.0] - 2026-12-12

### Added
- `nucode-boards`: validated catalog of 21 NUCODE products with explicit class and support status (modules, dev kits, RF transceiver, Linux SoM, accessories); optional LEDs/buttons/peripheral maps; reserved storage windows; JSON and linker `memory.x` emission.
- `nucode-core`: `Led`, `Button`, `Region` over embedded-hal 1.x and embedded-storage, with mock-based tests.
- `nucode-macros`: `#[nucode::main]` (optional `Spawner`, `config = ...`).
- `nucode`: SDK with generated per-board modules for NU-32, NU-40, NU-40 DK, NU-54, NU-54V, NU-54V DK, NU-54NP (embassy-nrf) and NU-80 DK (embassy-stm32).
- `cargo-nucode`: boards, info, detect, doctor, new, init, validate, check, build, clean, size, convert (bin/hex/uf2), flash (swd/uf2/dfu/drag-drop, `--yes` required), run, monitor, debug; `--json`.
- Examples for blinky, buttons, UART, I2C, SPI, PWM, ADC, timers, watchdog, storage, USB serial, BLE peripheral/central, multitasking, low power, IMU; benchmark firmware; HIL harness.

### Notes
- No capability is hardware-verified. See `docs/compatibility-matrix.md`.
