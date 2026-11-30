#!/usr/bin/env bash
# Reproducible build-output comparison for the NU-40 DK blinky: nucode-rs vs the NUCODE Arduino core.
# Everything here is measured from build artifacts on the host; no hardware numbers.
# Requires: cargo, arm-none-eabi-size, arduino-cli. The Arduino core is installed into an isolated
# data directory (ARDUINO_DIRECTORIES_DATA below) so the user's Arduino setup is untouched.
#
#   tools/bench-size.sh [outfile.json]
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
out="${1:-$root/benchmarks/results/size-$(date +%F).json}"
work="${NUCODE_BENCH_DIR:-$(mktemp -d)}"
url=https://raw.githubusercontent.com/Nucode01/Adafruit_nRF52_Arduino/refs/heads/master/package_nuduino_index.json
export ARDUINO_DIRECTORIES_DATA="$work/arduino/data" ARDUINO_DIRECTORIES_USER="$work/arduino/user" ARDUINO_DIRECTORIES_DOWNLOADS="$work/arduino/dl"

sizes() { arm-none-eabi-size "$1" | awk 'NR==2 {printf "{\"text\":%d,\"data\":%d,\"bss\":%d}", $1, $2, $3}'; }
secs() { awk -v s="$1" -v e="$2" 'BEGIN {printf "%.1f", e - s}'; }

# Rust (clean build of the example crate for this board so the build time is meaningful).
cd "$root/examples"
rm -rf "$work/rust-target"
t0=$(date +%s.%N)
CARGO_TARGET_DIR="$work/rust-target" cargo build --release --example blinky --features nu40dk --target thumbv7em-none-eabihf 2>"$work/rust-build.log" || { tail -20 "$work/rust-build.log" >&2; echo "Rust build failed" >&2; exit 1; }
t1=$(date +%s.%N)
rust_elf="$work/rust-target/thumbv7em-none-eabihf/release/examples/blinky"
rust_deps=$(CARGO_TARGET_DIR="$work/rust-target" cargo tree --features nu40dk --target thumbv7em-none-eabihf -e normal --prefix none 2>/dev/null | sort -u | wc -l)

# Arduino core.
arduino-cli core update-index --additional-urls "$url" >/dev/null
arduino-cli core install nucode:nrf52 --additional-urls "$url" >/dev/null 2>&1 || true
a0=$(date +%s.%N)
# The core's post-build DFU-packaging step needs adafruit-nrfutil and may fail; only the ELF is used.
arduino-cli compile --fqbn nucode:nrf52:nu40dk --additional-urls "$url" --build-path "$work/arduino-build" "$root/benchmarks/arduino/blinky" >"$work/arduino-build.log" 2>&1 || true
a1=$(date +%s.%N)
ard_elf="$work/arduino-build/blinky.ino.elf"
[ -f "$ard_elf" ] || { echo "Arduino build produced no ELF" >&2; exit 1; }
heap=$(arm-none-eabi-size -A "$ard_elf" | awk '$1==".heap" {print $2}')

cat >"$out" <<JSON
{
  "kind": "measured-build-artifacts",
  "date": "$(date +%F)",
  "board": "nu40dk",
  "workload": "toggle the first LED every 500 ms",
  "tools": {"rustc": "$(rustc --version)", "arm_none_eabi_size": "$(arm-none-eabi-size --version | head -1)", "arduino_cli": "$(arduino-cli version | head -1)"},
  "rust": {"size": $(sizes "$rust_elf"), "clean_build_seconds": $(secs "$t0" "$t1"), "unique_crates": $rust_deps,
           "notes": "defmt over RTT, embassy executor and time driver, release profile opt-level s, lto"},
  "arduino": {"size": $(sizes "$ard_elf"), "heap_section_bytes": ${heap:-0}, "build_seconds_incl_core_compile": $(secs "$a0" "$a1"),
           "notes": "Adafruit-derived core with FreeRTOS and TinyUSB; the .heap section is counted in bss by size(1)"}
}
JSON
cat "$out"
