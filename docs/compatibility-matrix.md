# Compatibility matrix

Legend: **Compile** = a generated blinky/heartbeat project builds for the target. **HW** = run on physical hardware. Nothing is hardware-verified: no NUCODE board was available during development.

| Board | Rust target | HAL | Board data | Blinky/heartbeat | HW | Notes |
|---|---|---|---|---|---|---|
| NU-32 | thumbv7em-none-eabihf | embassy-nrf `nrf52832` | implemented | Compile (heartbeat; no documented LED) | unverified | SWD only |
| NU-40 DK | thumbv7em-none-eabihf | embassy-nrf `nrf52840` | implemented | Compile (also hand-written `examples/nu40`) | unverified | UF2 flashing not wired into `cargo nucode flash`; probe-rs path only |
| NU-54V DK | thumbv8m.main-none-eabihf | embassy-nrf `nrf54l15-app-s` | implemented | Compile (generated project, LED P2.09) | unverified | probe-rs chip name `nRF54L15` unchecked |
| NU-40 / NU-54 / NU-54NP modules | as MCU | embassy-nrf | not modelled | none | unverified | no board pin/LED data; use the DK definition's MCU |
| NU-87 (RTL8720DF) | not determined | none known | blocked | none | unverified | Realtek MCU, no Embassy HAL; Ameba SDK is the vendor route |
| NU53, NU57, NU71, NU72, NU-95, NU-80 DK, NU-87 TinyDK | unknown | unknown | blocked by missing docs | none | unverified | MCU not stated |
| NU-80 | n/a | n/a | unsupported by hardware | none | n/a | RF transceiver, not an MCU |
| NC-M8P | Cortex-A53/M7 | none | out of scope | none | unverified | Linux-class SoM |

Compile results are recorded in `docs/progress.md` with the exact command and date.
