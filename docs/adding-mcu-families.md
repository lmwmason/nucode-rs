# Adding an MCU family

A family needs: a Rust target, memory map, a HAL (or PAC plus handwritten drivers), a startup/linker story, and a probe or bootloader flow.

1. Check what exists: Embassy, a vendor HAL, `probe-rs chip list`. Reuse before writing. Record what you found in [`upstream-support.md`](upstream-support.md).
2. Add a `Family` variant and, if pin naming differs, handle it in `PinIdent`.
3. Add an `Mcu` constant in `catalog.rs`: ports as bit masks (use the HAL's generated pin list, not memory), memory regions from the vendor's data, `probe_rs_chip` only if `probe-rs chip list` contains it, and the HAL crate/features.
4. Teach `tools/gen_boards.py` where the HAL's peripheral list lives (`nrf_peripherals` / `stm32_peripherals` are the two existing readers) and add a `crates/nucode/src/hal_<family>.rs` with `Led`, `Button`, `led`, `button`, plus bus bundles.
5. If there is no HAL: generate a PAC from an SVD (`svd2rust`), then write startup code, a linker script and minimal GPIO/UART/timer/interrupt drivers. Check the SVD's license first. [`rtl8720df.md`](rtl8720df.md) is a worked example of a family that stops at this step for lack of an SVD and a clear license.
6. A family is *supported* only when generated projects build and tests pass. It is *hardware-verified* only after running on a board.
