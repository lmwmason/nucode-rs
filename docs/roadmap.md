# Roadmap and progress

Done: hardware audit (partial: see "Not found" in the catalog), board data + validation for NU-32, NU-40 DK, NU-54V DK, CLI, generated blinky projects.

Next, in order:
1. Read the unread sources: NU-80 DK start guides, NU-72 sub-pages, NU-54V schematic/user manual, NU-87 downloads, Nucode01 Arduino repos.
2. Install probe-rs; verify chip names; test `cargo nucode flash` against a real board (needs hardware and the user's explicit go-ahead).
3. `nucode` BSP crate: typed `Board` with LEDs/buttons per board, prelude, async delay helpers.
4. Examples: button, UART, I2C, SPI, PWM, ADC, USB, BLE (via `trouble`), flash storage, low power.
5. CI matrix, compile-fail tests, benchmarks (needs hardware for any measured number).
6. Models for NU-40/NU-54/NU-54NP modules once pin-level facts are agreed.

Blocked: NU53/NU57/NU71/NU72/NU-95/NU-80 DK/NU-87 TinyDK (MCU not stated); NU-87 (no Rust HAL); NC-M8P (not a microcontroller).
