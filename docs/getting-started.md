# Getting started

## Install

```bash
rustup target add thumbv7em-none-eabihf thumbv8m.main-none-eabihf
cargo install probe-rs-tools --locked      # SWD flashing, RTT logs, GDB
sudo dnf install dfu-util                  # only for the NU-80 DK's DFU mode (Fedora)
cargo install --path crates/cargo-nucode
cargo nucode doctor
```

`doctor` lists what is missing and how to fix it. On Linux, probe-rs needs udev rules for non-root probe access (<https://probe.rs/docs/getting-started/probe-setup/>).

The SDK is not on crates.io yet. Point projects at a checkout with `--nucode-path` (or `NUCODE_PATH`).

## First project

```bash
cargo nucode boards                         # see supported products
cargo nucode new blink --board nu40dk --nucode-path ~/src/nucode-rs
cd blink
cargo nucode build --release                # prints flash and RAM usage
cargo nucode flash --dry-run --release      # shows what would happen
cargo nucode flash --yes --release          # writes to the connected board
```

The generated `src/main.rs`:

```rust
#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(board: Board) {
    let mut led = board.led;
    loop {
        led.toggle();
        delay_ms(500).await;
    }
}
```

Bare modules (NU-32, NU-40, NU-54, NU-54V, NU-54NP) have no LED, so their template logs a heartbeat over RTT instead. `cargo nucode flash` never writes without `--yes`.

## Project layout

| File | Purpose |
|---|---|
| `nucode.toml` | `board = "<id>"`, read by the CLI |
| `Cargo.toml` | `nucode` dependency with the board feature |
| `build.rs` | writes the linker `memory.x` from the board definition |
| `.cargo/config.toml` | default target |

`cargo nucode validate` checks that these agree.

## Logs

Firmware logs with `defmt` over RTT. Use `cargo nucode run --yes` (flash then stream) or `cargo nucode monitor` (attach only). Both need an SWD probe; UF2-only workflows have no log channel except USB serial (see `examples/usb_serial.rs`).
