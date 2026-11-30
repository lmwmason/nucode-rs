# Upstream support

Checked 2026-11-30.

| Component | Status | Source |
|---|---|---|
| `embassy-nrf` 0.11.0 | Has chip features for nRF52832, nRF52840 and nRF54L15 (`nrf54l15-app-s`); the three feature names used here were accepted by `cargo build` for all three boards (`nrf54l15-app-s` with `time-driver-grtc`) | crates.io |
| `embassy-executor` 0.10.0, `embassy-time` 0.5.1 | Used unchanged | crates.io |
| `embedded-hal` 1.x / `embedded-hal-async` | Implemented by `embassy-nrf`; the SDK exposes `embassy-nrf` peripherals directly rather than wrapping them | embassy-nrf docs |
| Zephyr | Board definitions for NU32, NU40 (`nucode_nu40`), NU54V DK (`nucode_nu54`) merged upstream under `boards/nucode/` | zephyrproject-rtos/zephyr |
| NUCODE Arduino core | Fork of Adafruit_nRF52_Arduino for NU-40 DK (`Nucode01/Adafruit_nRF52_Arduino`); not inspected | NUCODE GitBook |
| probe-rs | Not installed on the development host, so chip names `nRF52832_xxAA`, `nRF52840_xxAA`, `nRF54L15` have not been checked against `probe-rs chip list` | - |
| RTL8720DF (NU-87) | No Rust HAL found; not searched beyond crates.io names | - |

## Candidate upstream contributions

- A UF2 flashing runner for probe-rs-less workflows (NU-40 DK `BARAM-NU40`).
- Verify and, if missing, add the NUCODE boards' chips to probe-rs target lists.
- Nothing has been contributed or proposed yet.
