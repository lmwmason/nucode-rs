# Troubleshooting

| Symptom | Cause and fix |
|---|---|
| `error[not-authorized]` | Flashing needs `--yes`. Use `--dry-run` to preview. |
| `error[no-drive]` | The board is not in bootloader mode or not mounted. NU-40 DK: double-tap RESET. Pass `--mount-dir <path>` if it is mounted somewhere unusual. |
| `error[no-chip]` | probe-rs has no target for that MCU (nRF54L05). Use another method, or pass `--chip` only if you know a compatible target. |
| `error[tool-missing]` | `probe-rs` or `dfu-util` not installed: run `cargo nucode doctor`. |
| probe not listed / permission denied | Install the probe-rs udev rules and re-plug the probe. |
| `error[board-mismatch]` | `nucode.toml` and the `nucode` dependency's board feature disagree. Fix one. |
| `select one board feature` compile error | The `nucode` dependency needs exactly one board feature. |
| Linker error `region FLASH overflowed` | The image does not fit; the board reserves its last 16 KB (128 KB on NU-80 DK) for `board.storage`. Use `--release`, `opt-level = "s"`, `lto = true`. |
| `critical-section` feature conflict | `nrf-mpsl` (BLE) and `cortex-m/critical-section-single-core` cannot both be enabled; see `examples/Cargo.toml` (`*-ble` features). |
| LEDs dark on NU-40 DK over USB | GPIO supply may be 1.8 V; see [`boards.md`](boards.md). |
| `E0599: no field led` | That board has no LED (bare module). Use `board.p` pins. |
| Duplicate `#[no_mangle]` interrupt symbol | You bound an interrupt the SDK already binds. Build `nucode` with `default-features = false` and use `open_with(Irqs, ..)`. |
