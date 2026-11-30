# NUCODE hardware catalog

Verified 2026-11-30 against the NUCODE GitBook (<https://nucode.gitbook.io/nuseries/llms.txt>, the product index) and the Zephyr tree (`boards/nucode/`). "Not stated" means the source was read and does not say; it is not a claim that the feature is absent. Pin tables for products not listed with a board definition are in the linked pages and are not copied here.

Only three products have a machine-readable board definition (Zephyr devicetree). Those are the only ones modelled in `crates/nucode-boards`.

## MCU modules and development kits

| Product | MCU | Memory | Evidence | Page |
|---|---|---|---|---|
| NU-32 module | nRF52832 (Cortex-M4F, 64 MHz) | 512 KB flash, 64 KB RAM | Zephyr `nucode_nu32`; GitBook | [nu-32](https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu-32) |
| NU-40 module | nRF52840 (Cortex-M4F, 64 MHz) | 1 MB flash, 256 KB RAM | GitBook (module); Zephyr `nucode_nu40` is the DK | [nu-40](https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu-40) |
| NU-40 DK | nRF52840 | 1 MB / 256 KB; UF2 bootloader at 0xE0000 | Zephyr `nucode_nu40`; GitBook | [nu-40-dk](https://nucode.gitbook.io/nuseries/dks-1/nu-40-dk) |
| NU-54 module | nRF54L05 | 500 KB NVM, 96 KB RAM | GitBook variants table | [nu-54](https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu-54) |
| NU-54V module | nRF54L15 (Cortex-M33 128 MHz + RISC-V) | 1524 KB NVM, 256 KB RAM | GitBook variants table | same page |
| NU-54V DK | nRF54L15 | as above; onboard CMSIS-DAP | Zephyr `nucode_nu54`; [Nucode01/NU54DK_Zephyr_DTS](https://github.com/Nucode01/NU54DK_Zephyr_DTS) | [nu-54v-dk](https://nucode.gitbook.io/nuseries/dks/nu-54v-dk) |
| NU-54NP module | nRF54LM20B (Cortex-M33 + RISC-V + Axon NPU) | 2036 KB NVM, 512 KB RAM | GitBook | [nu-54np](https://nucode.gitbook.io/nuseries/modules/nu-54np) |
| NU53 module | "ARM CPU (dual core)", BLE | not stated | GitBook one-line summary only | [nu53](https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu53) |
| NU-72 module | not confirmed (page copies NU-32 text: 512 KB + 64 KB) | 512 KB + 64 KB per summary | GitBook index page only; sub-pages unread | [nu72](https://nucode.gitbook.io/nuseries/modules-1/wifi-+-ble-combo-module/nu72) |
| NU-87 module | RTL8720DF (KM4 Cortex-M33 200 MHz + KM0 Cortex-M23), Wi-Fi dual band + BLE 5.0 | 4 MB flash, 512 KB + 64 KB SRAM | GitBook | [nu-87](https://nucode.gitbook.io/nuseries/modules-1/wifi-+-ble-combo-module/nu-87) |
| NU-87 TinyDK | not stated | not stated | page "in preparation" | [nu-87-tinydk](https://nucode.gitbook.io/nuseries/dks-1/nu-87-tinydk) |
| NU57, NU71 | not stated | not stated | title/attachments only | [nu57](https://nucode.gitbook.io/nuseries/modules-1/wifi-+-ble-combo-module/nu57), [nu71](https://nucode.gitbook.io/nuseries/modules-1/wifi-+-ble-combo-module/nu71) |
| NU-95 (LTE-M / NB-IoT) | not stated | not stated | title only | [nu95](https://nucode.gitbook.io/nuseries/lte-m-nb-iot/nu95) |
| NC-M8P SoM | 4x Cortex-A53 + Cortex-M7, NPU (SoC vendor not named) | 32 GB eMMC, 32 MB QSPI, 6 GB LPDDR4 | GitBook; Linux-class, not a microcontroller target | [nc-m8p](https://nucode.gitbook.io/nuseries/modules/nc-m8p-system-on-module) |
| NU-80 module | none: Semtech SX1280 2.4 GHz transceiver | n/a | GitBook; needs a host MCU | [nu-80](https://nucode.gitbook.io/nuseries/modules/nu-80) |
| NU-80 DK | not stated | not stated | pin layout is an image; start guide PDFs unread | [nu-80-dk](https://nucode.gitbook.io/nuseries/dks/nu-80-dk) |

## Accessories (not MCU targets)

NU-DAP (CMSIS-DAP style programmer used for NU-54V DK drag-and-drop), NU-HC, JTAG Adapter, NU-IMU (LSM6DS3TR, I2C 0x6A/0x6B). See the GitBook `devices/` pages.

## Board facts used by the SDK

All from the Zephyr board files unless noted; see `crates/nucode-boards/src/data.rs`.

- **NU-40 DK**: LEDs P0.13-P0.16 (active high); buttons P0.11, P0.12, P0.24, P0.25 (active low); UARTE0 TX P0.06 RX P0.08 RTS P0.05 CTS P0.07; UARTE1 TX P1.02 RX P1.01; TWIM0 SDA P0.26 SCL P0.27; SPIM1 SCK P0.31 MOSI P0.30 MISO P1.08; SPIM3 SCK P1.15 MOSI P1.13 MISO P1.14 CS P1.12. Flash: double-tap RESET for UF2 (board id `BARAM-NU40`). Zephyr states the UF2 bootloader occupies 0xE0000-0xFC000 and the MBR the first 0x1000, so the SDK uses 0x1000..0xE0000 for applications. Zephyr's `board.c` raises the GPIO supply (REGOUT0) to 3.0 V when powered over USB; this is an NVM write the SDK does not do.
- **NU-32**: only UARTE0 (TX P0.06, RX P0.08, RTS P0.05, CTS P0.07) is defined in Zephyr; no LEDs or buttons documented; SWD only (no USB).
- **NU-54V DK**: LEDs P2.09, P1.10, P2.07, P1.14; buttons P1.13, P1.09, P1.08, P0.04; UARTE20 TX P1.04 RX P1.05 RTS P1.06 CTS P1.07; UARTE30 TX P0.00 RX P0.01 RTS P0.02 CTS P0.03; TWIM22 SDA P1.02 SCL P1.03; PWM20 OUT0 P1.10; battery monitor P1.12/AIN5 (per the NU54DK DTS README). Flash: drag-and-drop `.hex` to the DAP drive, or pyOCD/J-Link.
- **Port widths** for nRF54L15 (P0: 5, P1: 16, P2: 11) come from the nRF54L15 pinout as I know it, not from a NUCODE source. The module pin table only shows P0.00-P0.04, P1.00-P1.14, P2.00-P2.10. Verify against Nordic's product specification.

## Not found

No NUCODE source gave onboard sensors, battery monitoring (except NU-54V DK VBAT_MON), or bootloader details for NU-32/NU-40/NU-54 modules. The NU-40 DK Arduino core is [Nucode01/Adafruit_nRF52_Arduino](https://github.com/Nucode01/Adafruit_nRF52_Arduino) (not read).
