# Board guides

Run `cargo nucode info <id>` for the live data; this page adds practical notes. Nothing here has been verified on hardware.

## NU-40 DK (`nu40dk`, nRF52840)

- LEDs P0.13-P0.16 (active high), buttons P0.11, P0.12, P0.24, P0.25 (active low).
- `board.uart` = UARTE0 on P0.06/P0.08 (the USB debug-serial route per the Arduino core), `board.uart1`, `board.i2c` (TWIM0, P0.26/P0.27), `board.spi` (SPIM1), `board.spi3`.
- **Flashing:** double-tap RESET (or hold BUTTON0 while plugging USB) and run `cargo nucode flash --yes --method uf2`. Falls back to `--method swd` with a probe. The UF2 family id (0xADA52840) comes from NUCODE's Arduino core `boards.txt`.
- **Flash layout:** applications link at 0x1000 (no SoftDevice) up to 0xDC000; 0xDC000-0xE0000 is the `board.storage` region, the UF2 bootloader sits at 0xE0000. NUCODE's Arduino core links at 0x26000 for SoftDevice S140; this SDK does not use a SoftDevice. Flash a UF2 over the existing bootloader only; do not overwrite it.
- **Supply:** Zephyr's `board.c` raises the GPIO supply (UICR REGOUT0) to 3.0 V when the board is USB powered; this SDK does not write UICR, so GPIO may run at 1.8 V and not light the LEDs. Unverified on hardware.

## NU-54V DK (`nu54vdk`, nRF54L15)

- LEDs P2.09, P1.10, P2.07, P1.14; buttons P1.13, P1.09, P1.08, P0.04.
- `board.uart` (UARTE20, P1.04-P1.07), `board.uart30`, `board.i2c` (TWIM22, P1.02/P1.03; NFC pins are used as GPIO, so the SDK enables `nfc-pins-as-gpio`).
- Battery monitor on P1.12 (AIN5) per NUCODE's DTS README.
- **Flashing:** drag-and-drop (`--method drag-drop-hex`) onto the drive `N54V2PRE` with switch 1 "DISABLE SWD" OFF; or SWD (onboard CMSIS-DAP via probe-rs, or external J-Link with the switch ON). Keep the onboard DAP firmware current (NUCODE publishes updates).

## NU-80 DK (`nu80dk`, STM32F411CE)

- From the start guide: LED1 on PC13, a second LED on PB7; polarity not stated (`board.led` toggling works regardless).
- **Flashing:** hold BOOT0, tap RESET, release BOOT0; `cargo nucode flash --yes` runs `dfu-util -a 0 -s 0x08000000:leave -D app.bin`. Or SWD with a J-Link on the 10-pin connector.
- The radio (SX1280) wiring to the MCU is not documented, so no SX1280 bus is mapped.
- Storage is the last 128 KB sector (0x08060000).

## Modules (`nu32`, `nu40`, `nu54`, `nu54v`, `nu54np`)

Bare modules: no LED, button or documented peripheral map except NU-32's UART0 (Zephyr default). Use `board.p` for every native peripheral and wire your own carrier.
`nu54` (nRF54L05) and `nu54np` (nRF54LM20B) are **experimental**: probe-rs 0.32.0 lists no nRF54L05 target and only `nRF54LM20A` for the LM20 family; embassy-nrf names only LM20A.

## Not MCU targets

NU-80 (SX1280 transceiver), NC-M8P (Linux SoM), NU-DAP, NU-HC, JTAG Adapter, NU-IMU. See [`hardware-catalog.md`](hardware-catalog.md) for how to integrate them (for example `examples/sensor_imu.rs` reads an NU-IMU).
