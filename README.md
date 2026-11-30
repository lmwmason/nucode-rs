# nucode-rs

Rust tooling for [NUCODE](https://nucode.gitbook.io/nuseries/) nRF-based boards. Independent community project; not affiliated with or endorsed by NUCODE.

## What works today

- `nucode-boards`: validated, sourced board definitions for **NU-32**, **NU-40 DK**, **NU-54V DK**.
- `cargo-nucode`: scaffolds an [Embassy](https://embassy.dev) project for a board, builds it, and wraps `probe-rs` for flash/run/monitor/debug.
- Generated blinky projects compile for all three boards (see `docs/progress.md`).

**Nothing has been run on physical hardware.** See `docs/compatibility-matrix.md` and `docs/hardware-catalog.md` for what is known, unknown and blocked.

## Quick start

```bash
rustup target add thumbv7em-none-eabihf thumbv8m.main-none-eabihf
cargo install --path crates/cargo-nucode
cargo nucode doctor
cargo nucode new blink --board nu40dk && cd blink
cargo nucode build --release
cargo nucode flash --yes --release   # writes to the connected board; needs probe-rs
```

## Not built yet

BSP crate with an Arduino-style prelude, driver crate, peripheral examples beyond blinky, benchmarks, support for non-nRF NUCODE products. See `docs/roadmap.md`.

Licensed under MIT or Apache-2.0, at your option.
