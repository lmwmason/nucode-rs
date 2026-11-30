# Architecture

Deliberately small. The SDK does not wrap `embassy-nrf`; it supplies what is NUCODE-specific.

- `crates/nucode-boards` (`no_std`): declarative `Board` structs (MCU, memory, pins, LEDs/buttons, peripheral maps, flash methods, sources) plus `validate()` which rejects out-of-range pins, two peripherals on one pin, overlapping memory regions and missing flash methods/sources. This is the single source of truth for the CLI and the project templates. Adding a board means adding a `static Board` and a test run, with no CLI changes.
- `crates/cargo-nucode` (host): `boards`, `info`, `new`, `init`, `check`, `build`, `clean`, `flash`, `run`, `monitor`, `debug`, `doctor`. It generates a plain Embassy project (Cargo.toml, `memory.x`, linker config, `main.rs`) from the board definition and shells out to `cargo` and `probe-rs`. Commands that write flash require `--yes`.
- `examples/nu40`: hand-written reference firmware, kept outside the workspace (embedded target; the workspace is host-tested).

Not built yet: a `nucode` BSP crate with an Arduino-style prelude, `#[nucode::main]`, a driver crate, and non-nRF targets. The generated projects use `embassy-nrf` directly so users keep full HAL access.
