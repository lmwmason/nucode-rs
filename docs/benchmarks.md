# Benchmarks

Rules: results are labelled **measured** (taken from this machine's build artifacts, reproducible with the script named), **prepared** (firmware exists and cross-compiles, but no number has been collected because it needs hardware), or **planned**. No hardware number appears in this repository without a stored raw capture. Nothing here claims Rust is inherently faster or smaller than C/C++; the numbers compare two specific programs built with specific tools.

## Measured: build artifacts (no hardware)

Reproduce: `tools/bench-size.sh` (builds both programs, writes `benchmarks/results/size-<date>.json`). Workload: toggle the NU-40 DK's first LED every 500 ms.

Result of the run on 2026-11-30 (rustc 1.100.0, GNU size 2.45, arduino-cli 1.5.2-rc.1; raw file `benchmarks/results/size-2026-11-30.json`):

| | nucode-rs (`examples/blinky.rs`) | NUCODE Arduino core 1.0.2 (`benchmarks/arduino/blinky`) |
|---|---|---|
| text (flash, code and rodata) | 10,124 B | 20,900 B |
| data (flash and RAM) | 80 B | 480 B |
| bss as reported by `size` | 1,744 B | 235,040 B, of which the reserved `.heap` section is 232,424 B |
| bss without the heap reservation | 1,744 B | 2,616 B |
| clean build time | 75.9 s (all 119 unique normal-dependency crates compiled) | 12.1 s (core compiled by `arduino-cli`) |

What the numbers do and do not say: flash use of this particular LED program is about half in the Rust build; most of the Arduino bss is a heap region the core reserves whether the sketch allocates or not; Rust builds from source with a much larger dependency graph and takes longer cold. They say nothing about runtime speed, power or other programs.

Interpretation caveats, stated up front:

- The programs are **not feature-equivalent**. The Arduino build is NUCODE's Adafruit-derived core with FreeRTOS and TinyUSB linked in; the Rust build is an Embassy executor and time driver plus `defmt` over RTT, with `lto = true`, `opt-level = "s"`.
- `size(1)` reports the Arduino core's reserved heap (the `.heap` section) as part of "bss", so its static RAM figure is dominated by a reservation, not by data the program uses. The script records the `.heap` size separately.
- Build time for Arduino includes compiling the core once; the Rust figure is a clean build including all dependencies.

## Prepared: needs hardware

Firmware in `examples/` (cross-compiled for every nRF board by `tools/check-all.sh`):

| Metric | Firmware | Setup | Notes |
|---|---|---|---|
| GPIO write latency | `bench_gpio_toggle` | scope on spare pin 1 | period of the tight loop is the write cost |
| Interrupt response | `bench_irq_latency` | wire spare pin 1 to 2, scope pins 1 and 3 | edge to response, async wake path |
| Timer accuracy | `bench_timer_accuracy` | frequency counter on spare pin 1 | expect 500 Hz; record error and jitter |
| Scheduling overhead | `bench_sched_overhead` | none; RTT log | cycles per task hand-off via DWT |
| Startup latency | `bench_startup` | scope on supply and spare pin 1 | includes HAL and clock init |
| UART throughput | `bench_uart_throughput` | host serial capture | 256 KiB at 1 Mbaud; device-side time is logged |
| Power | `low_power` | current meter or power profiler | average over at least 60 s |

Equivalent Arduino sketches for the same measurements are to be written in `benchmarks/arduino/` (only `blinky` exists today).

## Planned

Zephyr and vendor-SDK comparisons (the `west` tool is not installed on the development machine), flash/RAM per example, generated-assembly inspection for the GPIO path.

## Procedure for hardware runs

1. Record board, power source, probe, tool versions.
2. Flash with `cargo nucode flash --yes --release`, then run the measurement.
3. Store the raw capture (scope CSV, logic-analyzer file, RTT log) next to the result under `benchmarks/results/<board>/<date>/`.
4. Report mean, min, max and the number of samples.
