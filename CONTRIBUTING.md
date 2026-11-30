# Contributing

Thanks for helping. This project is an independent community effort, not affiliated with or endorsed by NUCODE.

## Ground rules

- **Never invent hardware facts.** Pin maps, memory addresses, polarities and flashing procedures need a source (vendor page, schematic, Zephyr/Arduino board files, HAL metadata). Put the URL in the product's `sources`. If a source does not say, leave it out or mark it unverified.
- **Never claim hardware verification** without a physical test and evidence (see `docs/hardware-validation.md`).
- Prefer reusing upstream crates over duplicating them, and upstream fixes over private forks.
- Do not weaken or delete tests to get green.

## Workflow

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
tools/check-all.sh            # cross-compile every example for every board (slow)
tools/hil/test_harness.sh     # tests the hardware harness without hardware
```

Embedded crates (`crates/nucode`, `examples`) are outside the Cargo workspace because they only build for their targets; `tools/check-all.sh` and `cargo clippy --target ...` cover them. After changing `crates/nucode-boards`, regenerate board modules with `tools/gen_boards.py` (see `docs/adding-boards.md`) and commit the result.

## Commits

Small, conventional commits (`feat:`, `fix:`, `docs:`, `test:`, `chore:`), each one building and passing tests. Update `docs/progress.md` and `CHANGELOG.md` for user-visible changes.

## Licensing

Contributions are dual-licensed MIT OR Apache-2.0. Do not add vendor code with incompatible or unclear licenses (see `docs/rtl8720df.md` for an example of why).

## Reporting issues

Include the board id, `cargo nucode doctor --json`, the command and its output. Security issues: see `SECURITY.md`.
