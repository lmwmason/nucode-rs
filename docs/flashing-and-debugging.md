# Flashing and debugging

`cargo nucode flash` builds, then turns the chosen method into a plan (print it with `--dry-run`) and runs it only with `--yes`.

| Method | Boards | Does |
|---|---|---|
| `swd` | all MCU products | `probe-rs download --chip <chip> --verify <elf>` |
| `uf2` | NU-40 DK | converts the ELF to UF2 (256-byte blocks, family 0xADA52840) and writes `FIRMWARE.UF2` to the drive whose `INFO_UF2.TXT` has `Board-ID: BARAM-NU40` |
| `drag-drop-hex` | NU-54V DK | writes `<package>.hex` to the drive labelled `N54V2PRE` |
| `dfu` | NU-80 DK | writes `<package>.bin`, runs `dfu-util -a 0 -s 0x08000000:leave -D <bin>` |

Default is the board's first documented method; select with `--method`. `--mount-dir` skips drive discovery. Environment overrides: `NUCODE_PROBE_RS`, `NUCODE_DFU_UTIL`, `NUCODE_CARGO`.

Other commands: `run --yes` (flash + RTT), `monitor` (attach), `debug` (GDB server), `detect` (list probes and UF2 drives), `size`, `convert --format bin|hex|uf2`. All have `--json` where output is structured.

## Safety

- No command writes to hardware without `--yes`.
- UF2 flashing replaces only the application region; the bootloader is not touched. Do not flash with SWD over the NU-40 DK's bootloader area.
- The NU-54V DK drag-and-drop path needs switch 1 OFF; with it ON the onboard probe is disconnected.

## Not yet verified

Every workflow is tested with mock drives and fake tools (`crates/cargo-nucode/tests/cli.rs`) but none has touched a board. See [`hardware-validation.md`](hardware-validation.md).
