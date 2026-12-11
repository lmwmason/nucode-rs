# Progress log

Dates are 2026-11-30 (development session). Every result below was produced by the command shown; CI workflows have **not** run.

## Verification results

| Check | Command | Result |
|---|---|---|
| Format | `cargo fmt --all -- --check` (plus `crates/nucode`, `examples`) | clean |
| Lint (host) | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Lint (embedded) | `tools/clippy-embedded.sh` | clean for all 8 boards (SDK crate + all examples) |
| Host tests | `cargo test --workspace` | 99 passed, 0 failed (1 doc-test ignored) |
| Macro compile-fail | `trybuild` fixtures in `crates/nucode-macros/tests/ui` | 5 cases pass; 6 unit tests |
| CLI integration | `crates/cargo-nucode/tests/cli.rs` | 24 tests: all commands without hardware, fake `probe-rs`/`dfu-util`/`cargo`, mock UF2/drag-drop drives, `--yes` guard |
| Generated-code drift | `crates/cargo-nucode/tests/generated.rs` | 5 tests checking generated boards against the catalog |
| HIL harness | `tools/hil/test_harness.sh` | passes (fake probe) |
| Cross-compile, release | `tools/check-all.sh` | all 11 configurations built: nu32 (13 examples), nu40 (12), nu40dk (21), nu54 (11), nu54v (11), nu54vdk (19), nu54np (11), nu80dk (4), plus BLE variants nu32/nu40/nu40dk (`ble_peripheral`, `ble_central`) |
| Project scaffolding end to end | `cargo nucode new app --board nu40dk|nu80dk --nucode-path <repo>` from outside the repo, then `cargo nucode build --release` | both built (NU-40 DK: 10,204 B flash; NU-80 DK: 9,048 B flash) |
| Generated-code drift | `tools/gen_boards.py` then `git diff` | no differences |
| Rustdoc | `cargo doc --no-deps --features nu40dk --target thumbv7em-none-eabihf` in `crates/nucode` | builds |
| Size benchmark | `tools/bench-size.sh` | measured; see [`benchmarks.md`](benchmarks.md) |

Not run: GitHub Actions, `cargo deny`, `cargo doc` for the embedded crate, anything on hardware.

## Milestones

1. Hardware audit: GitBook index, Zephyr board files, Nucode01 repositories, NU-80 DK start guide, HAL metadata, probe-rs target database. Corrected an earlier wrong assumption (nRF54L port widths).
2. Board model redesign: product classes, optional components, validation, 21-product catalog.
3. SDK: `nucode-core`, `nucode-macros`, `nucode`, generated per-board modules, storage windows.
4. CLI: discovery, scaffolding on the SDK, build/size/convert, UF2/DFU/drag-drop/SWD plans, JSON, structured errors.
5. Examples (blinky ... BLE), benchmark firmware, HIL harness, cross-compile and lint scripts.
6. RTL8720DF investigation: documented blocker with evidence.
7. Docs.

## Findings worth knowing

- embassy-nrf's nRF54LM20 SAADC inputs appear copied from the nRF54L15 and disagree with the NU-54NP pin table (candidate upstream fix).
- probe-rs 0.32.0 has no nRF54L05 or nRF54LM20B target.
- `critical-section` implementations from `nrf-mpsl` and `cortex-m` cannot coexist, hence the `*-ble` example variants.
- GitBook file attachments (datasheets) return 404. The `.md` version of each module page (append `.md` to the URL) and the site search MCP exposed the MCU and pin tables for NU-53, NU-72, NU-87 and NU-95; NU57 and NU71 pages are empty.

## 2026-12-12: previously blocked products re-researched

Appending `.md` to GitBook page URLs and using the site's documentation-search MCP surfaced module pages that the earlier pass missed. Results: NU-53 = nRF5340, NU-95 = nRF9151-LACA, NU-72 = nRF7002 Wi-Fi companion IC (not an MCU), NU-87 = RTL8720DF with a published pad table. NU57 and NU71 pages are empty. NU-53 and NU-95 were added to the SDK; every example cross-compiles for both (`tools/check-all.sh nu53 nu95`), embedded clippy is clean and `cargo nucode new` projects build. Nothing is hardware-verified.
