# Upstream support

Checked 2026-11-30.

| Component | State | Notes |
|---|---|---|
| `embassy-nrf` 0.11.0 | nRF52832, nRF52840, nRF54L05, nRF54L15, nRF54LM20 (`nrf54lm20-app-s`) | Used unchanged. nRF54 secure-mode names (`SERIAL20`, `WDT0`, `RRAMC`) differ from nRF52 (`TWISPI0`, `WDT`, `NVMC`), which is why board modules are generated from the HAL's own peripheral list. |
| `embassy-stm32` 0.6.0 | `stm32f411ce` | Peripheral list read from the crate's generated `_generated.rs`. |
| `embassy-executor` 0.10.0, `embassy-time` 0.5.1, `embassy-sync` 0.8, `embassy-usb` 0.6 | used | |
| `embedded-hal` 1.x / `embedded-hal-async` | implemented by both HALs | `nucode-core` is written against the traits. |
| `trouble-host` 0.8 + `nrf-sdc`/`nrf-mpsl` 0.4 | BLE on nRF52832/52840 | Used in `examples/ble_*`. The controller is Nordic's binary (LicenseRef-Nordic-5-Clause, Nordic devices only); crates.io delivers it, this repository does not redistribute it. BLE on nRF54 and STM32 is not provided here. |
| `probe-rs` 0.32.0 | `nRF52832_xxAA`, `nRF52840_xxAA`, `nRF54L15`, `nRF54LM20A`, `STM32F411CE` | **No nRF54L05, no nRF54LM20B.** |
| Zephyr | `boards/nucode/`: `nucode_nu32`, `nucode_nu40`, `nucode_nu54` (NU-54V DK) | primary source for pin maps |
| NUCODE Arduino core | `Nucode01/Adafruit_nRF52_Arduino`, only `nu40dk_nrf52840`; STM32 core for NU-80 DK is the generic STM32duino per the start guide | UF2 family id and S140 layout |
| Realtek RTL8720DF | no Rust HAL, no SVD; `ameba-rust` covers only RTL8721F | see [`rtl8720df.md`](rtl8720df.md) |

## Gaps found, and candidate upstream contributions

Nothing below has been proposed or submitted.

1. **embassy-nrf, nRF54LM20 SAADC inputs.** `src/chips/nrf54lm20_app.rs` implements `impl_saadc_input!` for P1.04-07 and P1.11-14, identical to the nRF54L15 list. The NU-54NP module table labels P1.00 as AIN0, P1.31 AIN1, P1.30 AIN2, P1.29 AIN3, P1.06 AIN4, P1.05 AIN5, P1.04 AIN6, P1.03 AIN7. Either the table is for a different pin mapping than the HAL assumes or the HAL list was copied from the L15. Needs the nRF54LM20 product specification to settle, then a PR.
2. **probe-rs targets** for nRF54L05 and nRF54LM20B: only `nRF54L15` and `nRF54LM20A` are listed. A target description PR would let `cargo nucode flash` work on the NU-54 and NU-54NP modules without a substitute chip.
3. **UF2 flashing for `probe-rs`-less users**: the UF2 writer in `cargo-nucode` (`formats::to_uf2`) is generic and could become a small crate.
4. **Board descriptions for Embassy/probe-rs:** the declarative `nucode-boards` format could inform a generic board-definition crate; the Zephyr devicetree route was considered, but devicetree is not usable without Zephyr's tooling, so board data is plain Rust.
5. **NUCODE documentation:** the GitBook file attachments (datasheets) return 404 and two product pages contain only titles; the NU57 and NU71 pages are empty, so publishing their MCU and pin tables would unblock those two. The NU-87 pin table is public as text, but the RTL8720DF still has no Rust PAC.
