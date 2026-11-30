# Progress log

## 2026-11-30 compile verification (rustc 1.100.0, Fedora, host x86_64)

| Check | Command | Result |
|---|---|---|
| Host tests | `cargo test --workspace` | 7 passed (5 board validation, 2 scaffold) |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| Format | `cargo fmt --all -- --check` | clean |
| NU-32 firmware | `cargo nucode new app --board nu32 && cargo nucode build --release` | built, thumbv7em-none-eabihf |
| NU-40 DK firmware | same with `nu40dk`; also `examples/nu40` | built, thumbv7em-none-eabihf |
| NU-54V DK firmware | same with `nu54vdk` | built, thumbv8m.main-none-eabihf |
| Flash guard | `cargo nucode flash` without `--yes` | refused |

No firmware was flashed; no hardware was connected. Firmware size reporting uses the host `size` tool when available and was not checked.
