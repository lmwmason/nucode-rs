# API reference

Generated rustdoc is the reference: build it per board, for example

```bash
cd crates/nucode && cargo doc --no-deps --features nu40dk --target thumbv7em-none-eabihf
```

(`nucode-boards`, `nucode-core` and `nucode-macros` document on the host with `cargo doc --workspace --no-deps`.) This page is the map.

## `nucode`

| Item | Meaning |
|---|---|
| `#[nucode::main]` | async entry point: `fn(Board)` or `fn(Board, Spawner)`; `config = expr` passes a HAL config |
| `Board` | onboard components for the selected board feature, plus `p: Free` |
| `Free` | every native HAL peripheral not claimed by an onboard component (`board.p.PWM0`, `board.p.SAADC`, ...) |
| `board.led`, `led1..` | `Led`: `on`, `off`, `set`, `toggle`, `is_on`; polarity handled |
| `board.button`, `button1..` | `Button`: `is_pressed`, `wait_for_press`, `wait_for_release`, `wait_for_press_debounced` |
| `board.uart`, `uart1`, ... | bundle owning the instance and pins; `open(config)` binds interrupts, `open_with(irqs, config)` uses yours |
| `board.i2c`, `board.spi` | same pattern; `spi.open` also returns the chip-select pin when the board wires one |
| `board.storage` | `Region` over the reserved flash window implementing `embedded_storage::nor_flash::NorFlash`, offsets relative to the window, bounds-checked |
| `delay_ms`, `delay_us`, `Ticker`, `Instant`, `Duration` | async time from `embassy-time` |
| `nucode::hal` | the HAL crate itself (`embassy-nrf` or `embassy-stm32`) |

Fields exist only where the board has the component, so `board.led` on a bare module is a compile error rather than a silent no-op. Bundles and `Board` are generated from `nucode-boards` by `tools/gen_boards.py`.

Exclusivity: `Board::from_hal` moves each claimed peripheral out of the HAL's `Peripherals`; `Free` holds only the rest. Using an onboard pin through `board.p` is impossible, and using `board.led` twice is a move error.

Cargo features: one board feature (`nu32`, `nu40`, `nu40dk`, `nu54`, `nu54v`, `nu54vdk`, `nu54np`, `nu80dk`); `defmt`; `irqs` (default) which binds the interrupts of the board's bus bundles.

## `nucode-core`

`Led<P>`, `Button<P>`, `Polarity` over `embedded-hal` 1.x / `embedded-hal-async`, and `Region<F>` / `RegionError` over `embedded-storage`. HAL-independent and tested on the host with mock pins.

## `nucode-boards`

`PRODUCTS`, `Product::find`, `validate`, `validate_all`, and with feature `std` the `emit` module (`memory_x`, `emit_link_config`, JSON). Use it from a `build.rs` to generate linker memory maps.

## `cargo-nucode`

Run `cargo nucode help`. JSON output: `boards --json`, `info --json`, `size --json`, `detect --json`, `doctor --json`; errors with `--json` are `{"error":{"code","message","hint"}}`.
