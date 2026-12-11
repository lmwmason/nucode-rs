# nucode-rs

Native Rust firmware tooling for [NUCODE](https://nucode.gitbook.io/nuseries/) boards. An independent community project; **not affiliated with or endorsed by NUCODE.**

```rust
#![no_std]
#![no_main]
use nucode::prelude::*;

#[nucode::main]
async fn main(board: Board) {
    let mut led = board.led;
    loop {
        led.toggle();
        delay_ms(500).await;
    }
}
```

Arduino-like on the surface; underneath it is [Embassy](https://embassy.dev) with Rust ownership: a pin is a value, an onboard LED you took cannot be driven from anywhere else, and every other native HAL peripheral stays available as `board.p`.

## Status

**Nothing has been run on physical hardware.** What exists is compile-verified (cross-compiled in release mode) and covered by host tests. See [`docs/compatibility-matrix.md`](docs/compatibility-matrix.md).

| | |
|---|---|
| Supported (compile-verified) | NU-32, NU-40, NU-40 DK, NU-53, NU-54V, NU-54V DK, NU-80 DK, NU-95 |
| Experimental | NU-54 (nRF54L05), NU-54NP (nRF54LM20B) |
| Blocked, with reasons | NU57, NU71 (documentation pages are empty); NU-87 and NU-87 TinyDK (RTL8720DF, no Rust HAL: [why](docs/rtl8720df.md)) |
| Not MCU targets | NU-72 (nRF7002 Wi-Fi companion IC), NU-80 (SX1280 radio), NC-M8P (Linux SoM), NU-DAP, NU-HC, JTAG Adapter, NU-IMU |

## What is in the repository

| Path | |
|---|---|
| `crates/nucode-boards` | validated catalog of every NUCODE product found (class, MCU, pins, memory, flashing, sources) |
| `crates/nucode-core` | HAL-independent `Led`, `Button`, bounds-checked flash `Region` |
| `crates/nucode-macros` | `#[nucode::main]` |
| `crates/nucode` | the SDK; board modules are generated from the catalog |
| `crates/cargo-nucode` | `cargo nucode`: boards, info, new, build, size, convert, flash, run, monitor, debug, detect, doctor |
| `examples/` | blinky, buttons, UART, I2C, SPI, PWM, ADC, timers, watchdog, storage, USB serial, BLE peripheral/central, multitasking, low power, IMU, benchmark firmware |
| `tools/` | `check-all.sh` (cross-compile everything), `clippy-embedded.sh`, `gen_boards.py`, `bench-size.sh`, HIL harness |
| `docs/` | catalog, compatibility matrix, architecture, guides, benchmarks, hardware-validation procedure |

## Quick start

```bash
rustup target add thumbv7em-none-eabihf thumbv8m.main-none-eabihf
cargo install probe-rs-tools --locked
cargo install --path crates/cargo-nucode
cargo nucode doctor
cargo nucode new blink --board nu40dk --nucode-path "$PWD"
cd blink && cargo nucode build --release
cargo nucode flash --dry-run --release      # flashing needs --yes
```

More: [`docs/getting-started.md`](docs/getting-started.md), [board notes](docs/boards.md), [Arduino migration](docs/arduino-migration.md), [troubleshooting](docs/troubleshooting.md).

## Verification

```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
tools/check-all.sh          # every example, every board, release builds (slow)
tools/clippy-embedded.sh    # clippy on the embedded crates
```

The GitHub Actions workflow in `.github/workflows/ci.yml` encodes the same matrix; **it has not yet run**, as the repository has not been pushed.

## Licensing and third-party notes

MIT OR Apache-2.0. The BLE examples pull Nordic's SoftDevice Controller libraries (`LicenseRef-Nordic-5-Clause`, nRF devices only) from crates.io; they are not redistributed here. No vendor code is copied into this repository.
