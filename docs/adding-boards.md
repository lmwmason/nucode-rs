# Adding a board

A board is one `static Product` in `crates/nucode-boards/src/catalog.rs`.

1. Reuse an `Mcu` constant, or add one (see [`adding-mcu-families.md`](adding-mcu-families.md)).
2. Add the `Product`: `class` (`McuModule` for a bare module, `DevelopmentBoard` otherwise), optional `leds`/`buttons`/`peripherals`, `flash_methods`, `storage` window, `support`, and **sources**. Leave anything the sources do not state empty or `Polarity::Unverified`; never guess.
   - Peripheral maps need `name` (`uart`, `i2c`, `spi` for the primary bus, so shared examples work), `kind`, and `hal_instance` (the HAL's type name, for example `TWISPI0`, `SERIAL20`).
3. Append it to `PRODUCTS`, then `cargo test -p nucode-boards --features std`. `validate` rejects out-of-range pins, pin conflicts, duplicate names, overlapping or out-of-MCU memory, storage outside flash, missing sources, and classes that cannot carry an MCU.
4. In `crates/nucode/Cargo.toml` add the board feature (chip feature and time driver of the HAL), and in `crates/nucode/src/boards/mod.rs` and `lib.rs` list it.
5. Run `tools/gen_boards.py` (nRF boards need only the cargo registry; STM32 boards need `--stm32-generated <embassy-stm32 _generated.rs>` from a prior build).
6. In `examples/Cargo.toml` add the feature (and `-ble` variant if applicable) and a pin for `spare.rs`.
7. `tools/check-all.sh <board>` and the host test suite must pass. Add the board to `tools/check-all.sh`, the CI matrix and `docs/`.

Third parties can ship a `nucode-boards`-style crate the same way; the `Product` type and `emit_link_config` do not depend on the built-in catalog.
