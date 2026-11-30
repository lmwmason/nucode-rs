#!/usr/bin/env bash
# Hardware-in-the-loop smoke test: flashes `examples/timers` onto a connected board and checks its RTT log.
#
# Refuses to run unless the operator names the board and authorizes flashing:
#   NUCODE_HIL_BOARD=nu40dk NUCODE_HIL_AUTHORIZED=yes tools/hil/run.sh
# Environment: NUCODE_PROBE_RS (probe-rs binary, default probe-rs), NUCODE_HIL_TIMEOUT (seconds, default 30),
#              NUCODE_HIL_ELF (use a prebuilt ELF instead of building).
set -eu
board="${NUCODE_HIL_BOARD:-}"
[ -n "$board" ] || { echo "set NUCODE_HIL_BOARD to a board id (cargo nucode boards)" >&2; exit 2; }
[ "${NUCODE_HIL_AUTHORIZED:-}" = "yes" ] || { echo "this flashes real hardware; set NUCODE_HIL_AUTHORIZED=yes to authorize" >&2; exit 2; }

root="$(cd "$(dirname "$0")/../.." && pwd)"
probe="${NUCODE_PROBE_RS:-probe-rs}"
timeout_s="${NUCODE_HIL_TIMEOUT:-30}"
json="$(cargo run -q --manifest-path "$root/Cargo.toml" -p cargo-nucode -- nucode info "$board" --json)"
chip="$(printf '%s' "$json" | sed -n 's/.*"probe_rs_chip":"\([^"]*\)".*/\1/p')"
target="$(printf '%s' "$json" | sed -n 's/.*"target":"\([^"]*\)".*/\1/p')"
[ -n "$chip" ] && [ -n "$target" ] || { echo "board $board has no probe-rs chip or target" >&2; exit 2; }

elf="${NUCODE_HIL_ELF:-}"
if [ -z "$elf" ]; then
  (cd "$root/examples" && CARGO_TARGET_DIR="target/$board" cargo build --release --example timers --features "$board" --target "$target")
  elf="$root/examples/target/$board/$target/release/examples/timers"
fi

log="$(mktemp)"
trap 'rm -f "$log"' EXIT
timeout "$timeout_s" "$probe" run --chip "$chip" "$elf" >"$log" 2>&1 || true
cat "$log"

for want in "tick 0" "tick 4" "long delay timed out: true"; do
  grep -q "$want" "$log" || { echo "HIL FAIL: log lacks '$want'" >&2; exit 1; }
done
echo "HIL PASS: $board ($chip) timers example logged the expected sequence"
