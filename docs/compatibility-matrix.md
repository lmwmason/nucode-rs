# Compatibility matrix

Status vocabulary: **hardware-verified** (run on a board, evidence stored), **compile-verified** (builds in release mode for the target; `tools/check-all.sh`, 2026-11-30), **implemented** (code and data exist, covered by host tests, not built end-to-end here), **experimental**, **blocked** (missing documentation, named reason), **unsupported by hardware** / **not an MCU target**.

**Nothing is hardware-verified.** No NUCODE board was available. "Compile-verified" means the firmware links for the right target and chip memory map; it says nothing about correct behaviour on the board.

## Products

| Product | Class | Rust target | HAL | Status |
|---|---|---|---|---|
| NU-32 | module | thumbv7em-none-eabihf | embassy-nrf | compile-verified (13 examples + BLE) |
| NU-40 | module | thumbv7em-none-eabihf | embassy-nrf | compile-verified (12 examples + BLE) |
| NU-40 DK | dev board | thumbv7em-none-eabihf | embassy-nrf | compile-verified (21 examples + BLE) |
| NU-53 (nRF5340) | module | thumbv8m.main-none-eabihf | embassy-nrf | compile-verified (11 examples); application core only, network core not programmed |
| NU-54 (nRF54L05) | module | thumbv8m.main-none-eabihf | embassy-nrf | experimental: compile-verified (11 examples), no probe-rs target |
| NU-54V (nRF54L15) | module | thumbv8m.main-none-eabihf | embassy-nrf | compile-verified (11 examples) |
| NU-54V DK | dev board | thumbv8m.main-none-eabihf | embassy-nrf | compile-verified (19 examples) |
| NU-54NP (nRF54LM20B) | module | thumbv8m.main-none-eabihf | embassy-nrf (LM20A) | experimental: compile-verified (11 examples); LM20B = LM20A unverified, SAADC pin list mismatch, see [`upstream-support.md`](upstream-support.md) |
| NU-80 DK | dev board | thumbv7em-none-eabihf | embassy-stm32 | compile-verified (4 examples) |
| NU-95 (nRF9151) | module | thumbv8m.main-none-eabihf | embassy-nrf | compile-verified (11 examples); GPIO and CPU only, no LTE modem or GNSS |
| NU57, NU71 | module | unknown | none | blocked: documentation pages are empty (NU57 has only a file attachment that returns 404) |
| NU-87 TinyDK | dev board | thumbv8m.main-none-eabihf (KM4) | none | blocked: page has no MCU text or pin table, only start-guide PDFs; presumably RTL8720DF |
| NU-87 (RTL8720DF) | module | thumbv8m.main-none-eabihf (KM4) | none | blocked: no Rust HAL and no board to validate boot path, ROM cut or image packaging (datasheet and Apache-2.0 headers now found); see [`rtl8720df.md`](rtl8720df.md) |
| NU-72 (nRF7002) | Wi-Fi companion IC module | n/a | n/a | not an MCU target: needs an external host over SPI/QSPI |
| NU-80 (SX1280) | RF transceiver | n/a | n/a | not an MCU target |
| NC-M8P | Linux SoM | n/a | n/a | not an MCU target |
| NU-DAP, NU-HC, JTAG Adapter | accessory | n/a | n/a | not an MCU target |
| NU-IMU | accessory | n/a | n/a | usable on any I2C board (`examples/sensor_imu.rs`, compile-verified) |

## Capability by board family (compile-verified examples)

| Capability | nRF52 (NU-32/40/40DK) | nRF54L (NU-54/54V/54VDK) | nRF54LM20 (NU-54NP) | STM32F411 (NU-80 DK) |
|---|---|---|---|---|
| GPIO out (`Led`) | DK | DK | n/a (bare) | yes |
| GPIO in / button interrupt | DK | DK | n/a | not mapped (no button documented) |
| UART / I2C / SPI bundles | per board map | per board map | via `board.p` | not mapped (pins not documented) |
| PWM | yes | yes | yes | not provided |
| ADC | yes | yes | yes (P1.06) | not provided |
| Timers / delays | yes | yes | yes | yes |
| Watchdog | yes | yes | yes | not provided |
| Flash storage | NVMC window | RRAMC window | RRAMC window | last 128 KB sector |
| USB | nRF52840 only (NU-40, NU-40 DK) | no example (nRF54L15 has none) | not provided (USBHS) | not provided |
| BLE peripheral/central | NU-32, NU-40, NU-40 DK (trouble + Nordic SoftDevice Controller) | not provided | not provided | n/a |
| Low-power example | yes (DC/DC) | yes (default config) | yes | n/a |
| Crypto, RNG | HAL available through `board.p` | HAL available | HAL available | HAL available |
| Wi-Fi / other radios | n/a | 802.15.4 via HAL not demonstrated | n/a | n/a |

"Not provided" means no `nucode` example or wrapper; the native HAL peripheral is still reachable through `board.p` when the HAL supports it.

## Flashing methods

| Board | Methods in `cargo nucode flash` | Tested with |
|---|---|---|
| NU-40 DK | uf2, swd | mock drives and fake `probe-rs`; no hardware |
| NU-54V DK | drag-drop-hex, swd | mock drive and fake `probe-rs`; no hardware |
| NU-80 DK | dfu, swd | fake `dfu-util`; no hardware |
| modules | swd | fake `probe-rs`; no hardware |
