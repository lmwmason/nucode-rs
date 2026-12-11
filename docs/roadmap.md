# Roadmap

What remains, in priority order. Items are limited by evidence (documentation, licensing, hardware), not by effort, unless stated.

## Needs hardware (the largest gap)

1. Run the procedure in [`hardware-validation.md`](hardware-validation.md) on an NU-40 DK, NU-54V DK and NU-80 DK; promote capabilities to `HardwareVerified`.
2. Confirm LED polarity on the NU-80 DK; confirm the NU-40 DK GPIO supply behaviour over USB.
3. Collect the benchmark measurements listed as *prepared* in [`benchmarks.md`](benchmarks.md).
4. Verify that LM20B equals LM20A for embassy-nrf/probe-rs, and the NU-54 module on an nRF54L05-compatible probe target.

## Needs documentation or vendor answers

5. NU57 and NU71: the documentation pages are empty (NU57 has only a GitBook file attachment that returns 404). Ask NUCODE which MCU they use. NU-53 (nRF5340) and NU-95 (nRF9151) were resolved on 2026-12-12 from the `.md` versions of their module pages.
6. NU-80 DK: schematic or pin layout text, the SX1280 wiring, LED polarity, buttons.
7. NU-87 / RTL8720DF: see [`rtl8720df.md`](rtl8720df.md): licensing clarification from Realtek, an SVD or datasheet, the boot chain.
8. Nordic nRF54LM20 product specification to settle the SAADC pin list mismatch in embassy-nrf.

## Can be done without hardware

9. Upstream PRs listed in [`upstream-support.md`](upstream-support.md) (needs the maintainer's go-ahead before anything is pushed or proposed).
10. BLE on nRF54 once `trouble`/`nrf-sdc` support is stable there; STM32 USB/UART bundles once the NU-80 DK pin layout is published.
11. An LSM6DS3 driver crate or vetted dependency for `sensor_imu`.
12. Publish: reserve crate names (all five checked free on 2026-11-30), set `nucode` metadata to crates.io versions, tag 0.1.0. Requires explicit authorization.
13. Run the CI workflow for the first time and fix whatever differs from the local environment.
