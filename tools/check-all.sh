#!/usr/bin/env bash
# Cross-compiles every example for every buildable board and prints a per-board summary.
# Usage: tools/check-all.sh [board ...]   (default: all boards)
set -u
cd "$(dirname "$0")/../examples"
declare -A TARGET=(
  [nu32]=thumbv7em-none-eabihf [nu40]=thumbv7em-none-eabihf [nu40dk]=thumbv7em-none-eabihf
  [nu53]=thumbv8m.main-none-eabihf [nu95]=thumbv8m.main-none-eabihf [nu54]=thumbv8m.main-none-eabihf [nu54v]=thumbv8m.main-none-eabihf [nu54vdk]=thumbv8m.main-none-eabihf
  [nu54np]=thumbv8m.main-none-eabihf [nu80dk]=thumbv7em-none-eabihf
  [nu32-ble]=thumbv7em-none-eabihf [nu40-ble]=thumbv7em-none-eabihf [nu40dk-ble]=thumbv7em-none-eabihf
)
boards=("$@"); [ ${#boards[@]} -eq 0 ] && boards=(nu32 nu40 nu40dk nu53 nu95 nu54 nu54v nu54vdk nu54np nu80dk nu32-ble nu40-ble nu40dk-ble)
fail=0
for b in "${boards[@]}"; do
  t=${TARGET[$b]}
  log=$(mktemp)
  # The *-ble variants link nrf-mpsl's critical-section implementation, which only the BLE examples pull in.
  case "$b" in *-ble) what=(--example ble_peripheral --example ble_central) ;; *) what=(--examples) ;; esac
  if CARGO_TARGET_DIR="target/$b" cargo build --release "${what[@]}" --features "$b" --target "$t" >"$log" 2>&1; then
    n=$(find "target/$b/$t/release/examples" -maxdepth 1 -type f -perm -u+x ! -name '*.so' ! -name '*-*' | wc -l)
    echo "ok   $b ($t): $n examples"
  else
    echo "FAIL $b ($t)"; grep -E "^error" -A8 "$log" | cut -c1-220 | head -40; fail=1
  fi
  rm -f "$log"
done
exit $fail
