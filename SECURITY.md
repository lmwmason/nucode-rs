# Security policy

## Supported versions

Only the latest `0.x` release receives fixes.

## Reporting a vulnerability

Please report privately through GitHub's "Report a vulnerability" (Security tab) on the repository, not in a public issue. Include affected versions, a description, and reproduction steps. We aim to acknowledge reports within 7 days.

## Scope notes

- `cargo-nucode` runs `cargo`, `probe-rs` and `dfu-util`, and writes files to mounted drives chosen by `--mount-dir` or discovery. It never writes to hardware without `--yes`.
- The firmware SDK does not include network services, cloud dependencies or secrets.
- BLE examples use Nordic's SoftDevice Controller binaries (LicenseRef-Nordic-5-Clause) fetched from crates.io; they are not redistributed in this repository.
- Dependencies are audited with `cargo deny` / `cargo audit` in CI configuration (`deny.toml`).
