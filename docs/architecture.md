# Architecture

```
nucode-boards ──(JSON, memory.x)──► cargo-nucode      host tool
      │                                  │ generates projects that depend on
      ├──(tools/gen_boards.py)──► nucode ┘
      │                            │  uses
      │                       nucode-core, nucode-macros
      └──► (build.rs of firmware)    │  wraps
                                 embassy-nrf / embassy-stm32 ──► embedded-hal 1.x
```

| Crate | Target | Role |
|---|---|---|
| `nucode-boards` | `no_std`, runs on the host | Single source of truth: `Class`, `Family`, `Mcu`, `Product` (pins, optional LEDs/buttons, peripheral maps, memory, storage, flash methods, support status, sources) and `validate`. With `std`: `memory_x`, `emit_link_config`, JSON. |
| `nucode-core` | `no_std`, host-testable | HAL-independent `Led`, `Button`, `Region` over embedded-hal 1.x / embedded-storage. |
| `nucode-macros` | host (proc macro) | `#[nucode::main]`. |
| `nucode` | embedded | One cargo feature per board. Generated `boards/<id>.rs` define `Board`, `Free`, `Storage` and bus bundles. `hal_nrf.rs` / `hal_stm32.rs` bind `nucode-core` to each HAL. Re-exports the HAL as `nucode::hal`. |
| `cargo-nucode` | host | CLI. Depends only on `nucode-boards`; shells out to cargo, probe-rs, dfu-util. |
| `examples` | embedded | Shared examples, selected by board feature; outside the workspace. |

## Design decisions

- **Ownership is the safety mechanism.** `tools/gen_boards.py` reads the HAL's own peripheral list (evaluating its cfg gates against the enabled features), moves onboard resources into `Board` fields and puts every remaining peripheral into `Free`. A board cannot hand out the same pin twice and `board.p` cannot reach claimed pins.
- **Boards are data, not code.** Adding a product is one `Product` and a regeneration; validation rejects inconsistent data at test time.
- **Classes, not assumptions.** Bare modules have no LEDs/buttons; RF transceivers and Linux SoMs never reach the firmware path (`new` refuses them with the reason).
- **No new HAL abstraction.** `Peri<T>` types and Embassy drivers are exposed; `nucode` adds naming, polarity, bundles and defaults.
- **Interrupt bindings are SDK-owned by default** (feature `irqs`) so `open(config)` needs no boilerplate; `open_with(Irqs, ..)` is the escape hatch.
- **Unsafe code:** none in this repository's crates.
- **Evidence-based status.** `Support::Supported(Status)` never reaches `HardwareVerified` without physical testing.

## Known limits

- The SDK modules are generated and committed; regenerate with `tools/gen_boards.py` after changing the catalog (CI should diff the result).
- `nucode` is nRF + STM32F4 only; other families need a HAL (see `adding-mcu-families.md`).
- `Led` on the NU-80 DK treats unverified polarity as active-high; `toggle` is unaffected.
