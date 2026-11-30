# Hardware validation procedure

No NUCODE board has been available during development, so nothing is hardware-verified. To promote a capability to `HardwareVerified`:

1. Record board, silicon revision, probe, host OS and tool versions.
2. Run the procedure below, store logs/photos or scope captures under `docs/validation/<board>/<date>/`.
3. Change the status in `crates/nucode-boards` and `docs/compatibility-matrix.md` in the same commit, citing the evidence directory.

| Capability | Procedure | Pass criterion |
|---|---|---|
| Flash (each method) | `cargo nucode flash --yes --method <m>` on `examples/blinky.rs` | LED blinks at 1 Hz; `--dry-run` plan matches what ran |
| LED polarity (NU-80 DK) | `examples/blinky.rs`, observe on/off state of `led.on()` | record whether active-high or low; update `Polarity` |
| Buttons | `examples/button.rs` | every button toggles the LED once per press, no double triggers |
| UART | `examples/uart.rs` with a serial terminal at 115200 8N1 | echo of every byte; check pins in `cargo nucode info` |
| I2C / IMU | `examples/i2c_scan.rs` with an NU-IMU | device at 0x6A or 0x6B |
| SPI | `examples/spi.rs` with MOSI wired to MISO | received bytes equal sent bytes |
| PWM / ADC | `examples/pwm.rs`, `adc.rs` with the spare pin from `examples/spare.rs` wired as documented | visible dimming; ADC tracks a potentiometer |
| Storage | `examples/storage.rs`, reset, run again | boot count increments across resets; firmware still boots |
| Watchdog | `examples/watchdog.rs` | chip resets about 3 s after feeding stops |
| USB | `examples/usb_serial.rs` | host enumerates a CDC device and echoes |
| BLE | `ble_peripheral` on one board, a phone scanner or `ble_central` on another | device "nucode" visible; notifications received |
| Low power | `examples/low_power.rs` measured with a current meter | record the average current; compare with the datasheet figure |
| Benchmarks | see [`benchmarks.md`](benchmarks.md) | raw captures stored with the result |

The hardware-in-the-loop harness is `tools/hil/run.sh` (see its header): it runs the procedure against a connected, explicitly authorized board and refuses to run without `NUCODE_HIL_BOARD` and `NUCODE_HIL_AUTHORIZED=yes`.
