# NUCODE hardware catalog

Verified 2026-11-30. Sources: the NUCODE GitBook (<https://nucode.gitbook.io/nuseries/llms.txt>, the product index), the Zephyr tree (`boards/nucode/`), the `Nucode01` GitHub organisation, the NU-80 DK start guide PDF, HAL metadata (embassy-nrf 0.11.0, stm32-metapac 21.0.0) and `probe-rs` 0.32.0's target list. "Not stated" means the source was read and does not say; it is not a claim the feature is absent. GitBook datasheet/schematic attachments return HTTP 404 to unauthenticated fetches, so their contents were **not read**.

Classification (`nucode-boards::Class`) separates what a product *is* from what Rust can do with it:

| Class | Meaning |
|---|---|
| McuModule | bare module; no LED, button or connector is assumed |
| DevelopmentBoard | kit with onboard components |
| RfTransceiver | radio needing a host MCU |
| LinuxSom | application-processor module, not a microcontroller |
| Accessory | programmer, adapter or sensor board |

## Products

| id | Product | Class | MCU / chip | Memory | Evidence | Rust support |
|---|---|---|---|---|---|---|
| `nu32` | NU-32 | module | nRF52832, Cortex-M4F | 512 KB flash, 64 KB RAM | Zephyr `nucode_nu32`; [page](https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu-32) | supported |
| `nu40` | NU-40 | module | nRF52840 | 1 MB, 256 KB | [page](https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu-40) | supported |
| `nu40dk` | NU-40 DK | dev board | nRF52840, UF2 bootloader | 1 MB, 256 KB | Zephyr `nucode_nu40`; [Arduino core](https://github.com/Nucode01/Adafruit_nRF52_Arduino) | supported |
| `nu54` | NU-54 | module | nRF54L05, Cortex-M33 | 500 KB, 96 KB | [page](https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu-54) | experimental (no probe-rs target) |
| `nu54v` | NU-54V | module | nRF54L15 | 1524 KB, 256 KB | same page | supported |
| `nu54vdk` | NU-54V DK | dev board | nRF54L15, onboard CMSIS-DAP | as above | Zephyr `nucode_nu54`; [DTS repo](https://github.com/Nucode01/NU54DK_Zephyr_DTS); [page](https://nucode.gitbook.io/nuseries/dks/nu-54v-dk) | supported |
| `nu54np` | NU-54NP | module | nRF54LM20B, Cortex-M33 + RISC-V + NPU | 2036 KB, 512 KB | [page](https://nucode.gitbook.io/nuseries/modules/nu-54np) | experimental (HAL/probe-rs know only LM20A) |
| `nu80dk` | NU-80 DK | dev board | STM32F411CE, Cortex-M4F | 512 KB flash, 128 KB SRAM | [start guide](https://stnucodepublic.blob.core.windows.net/public/NU80DK_StartGuide-ENv1.0.pdf) (STM32CubeMX walkthrough names STM32F411CEU6) | supported |
| `nu53` | NU-53 | module | nRF5340, dual Cortex-M33 (app + network) | app: 1 MB flash, 512 KB RAM; net: 256 KB, 64 KB | [page](https://nucode.gitbook.io/nuseries/modules/nu-53) (pin table P0.xx/P1.xx) | supported (app core only) |
| `nu57` | NU57 | module | not stated | not stated | [page](https://nucode.gitbook.io/nuseries/modules-1/wifi-+-ble-combo-module/nu57) (empty, file attachment returns 404) | blocked |
| `nu71` | NU71 | module | not stated | not stated | title only | blocked |
| `nu72` | NU-72 | Wi-Fi companion module | Nordic nRF7002 (Wi-Fi 6 IC, no application processor) | n/a | [page](https://nucode.gitbook.io/nuseries/modules/nu-72) (QSPI pin table) | not an MCU target |
| `nu87` | NU-87 | module | RTL8720DF (KM4 M33 + KM0 M23), Wi-Fi + BLE | 4 MB flash, 512+64 KB SRAM | [page](https://nucode.gitbook.io/nuseries/modules/nu-87) (31-pad table with PA/PB functions) | blocked, see [`rtl8720df.md`](rtl8720df.md) |
| `nu87tinydk` | NU-87 TinyDK | dev board | not stated (presumably NU-87) | not stated | pin layout "in preparation" | blocked |
| `nu95` | NU-95 (LTE-M/NB-IoT) | module | nRF9151-LACA (ordering code NCRC95N01GIS), Cortex-M33 | 1 MB flash, 256 KB RAM | [page](https://nucode.gitbook.io/nuseries/modules/nu-95) (pin table P0.00 to P0.31) | supported (CPU and GPIO only) |
| `nu80` | NU-80 module | RF transceiver | Semtech SX1280 (no MCU) | n/a | [page](https://nucode.gitbook.io/nuseries/modules/nu-80) | not an MCU target |
| `ncm8p` | NC-M8P | Linux SoM | 4x Cortex-A53 + Cortex-M7, NPU; SoC vendor not named | 32 GB eMMC, 32 MB QSPI, 6 GB LPDDR4 | [page](https://nucode.gitbook.io/nuseries/modules/nc-m8p-system-on-module) | not an MCU target |
| `nudap` | NU-DAP | accessory | programmer for NU-54V DK drag-and-drop | n/a | [page](https://nucode.gitbook.io/nuseries/devices/nu-dap) | n/a |
| `nuhc` | NU-HC | accessory | function not stated | n/a | [page](https://nucode.gitbook.io/nuseries/devices/nu-hc) | n/a |
| `jtagadapter` | JTAG Adapter | accessory | debug adapter | n/a | [page](https://nucode.gitbook.io/nuseries/devices/jtag-adapter) | n/a |
| `nuimu` | NU-IMU | accessory | LSM6DS3TR, I2C 0x6A/0x6B, Qwiic | n/a | [page](https://nucode.gitbook.io/nuseries/devices/nu-imu) | usable from any I2C board (`examples/sensor_imu.rs`) |

Also in the `Nucode01` organisation: `NUBOOT` (an MCUboot-derived bootloader for an "NU40-B-Dev02" kit with recovery on button S1/P0.11), `NU40_Devkit-devicetree` (`nu40_b_dev02` Zephyr files for NCS 2.7), BLE phone-app repos and `NU_nRF_DTM_CERT`. The NU40-B-Dev02 is not in the GitBook index and its relation to the NU-40 DK is unconfirmed; it is not catalogued.

## MCU facts used (and where they came from)

| MCU | GPIO ports (pins) | Source |
|---|---|---|
| nRF52832 | P0: 32 | embassy-nrf chip file |
| nRF52840 | P0: 32, P1: 16 | embassy-nrf; Nordic key features "48 general purpose I/O pins" |
| nRF54L05 / L15 | P0: 7 (0-6), P1: 17 (0-16), P2: 11 | Nordic's `nrf54l_05_10_15.dtsi` in Zephyr (`ngpios` 7/17/11); matches embassy-nrf. Module pads expose a subset (the NU-54 pin table lists P0.00-P0.04, P1.00-P1.14, P2.00-P2.10). An earlier version of this catalog assumed 5/16/11 and was wrong. |
| nRF54LM20 | P0: 10, P1: 32, P2: 11, P3: 13 | embassy-nrf; consistent with the NU-54NP pin table |
| STM32F411CE (48-pin) | PA0-15, PB (not PB11), PC13-15 | embassy-stm32's generated peripheral list |

probe-rs 0.32.0 target names: `nRF52832_xxAA`, `nRF52840_xxAA`, `nRF54L15`, `nRF54LM20A`, `STM32F411CE`. There is **no** nRF54L05 and no LM20B entry.

## Board facts

All from Zephyr board files, `Nucode01` repositories or the start guide, as cited in `crates/nucode-boards/src/catalog.rs`; `cargo nucode info <id>` prints them with sources. Highlights:

- **NU-40 DK:** LEDs P0.13-16, buttons P0.11/12/24/25, UART P0.06/08, I2C P0.26/27; Arduino core variant agrees (LED_BUILTIN 13, buttons 11/12/24/25, VBAT on A7). UF2 family 0xADA52840 and the "nosd" bootloader build from the Arduino core; the Zephyr partition map puts the bootloader at 0xE0000.
- **NU-54V DK:** LEDs P2.09/P1.10/P2.07/P1.14, buttons P1.13/09/08/P0.04, UART20 P1.04-07, UART30 P0.00-03, I2C22 P1.02/03, VBAT_MON P1.12; DAP drag-and-drop drive `N54V2PRE`, bootloader drive `N54V2P-BL`; schematic v2.1 (2026-09-29) fixed RTS/CTS pins.
- **NU-80 DK:** STM32F411CEU6; LED1 PC13, second LED PB7; BOOT0+RESET DFU; 10-pin SWD. Four LEDs are mentioned in the guide but only two GPIOs are configured in its walkthrough.

## Not found

Onboard sensors for any kit except the separate NU-IMU; bootloaders for the NU-32/NU-40/NU-54 modules; pin tables for NU-80 DK, NU-87 TinyDK, NU-DAP, NU-HC and the JTAG adapter (images only on the site); datasheet attachments for every module (404).
