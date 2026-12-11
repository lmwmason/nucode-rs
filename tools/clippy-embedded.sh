#!/usr/bin/env bash
# Runs clippy with -D warnings on the embedded crates (outside the Cargo workspace) for every board.
set -u
root="$(cd "$(dirname "$0")/.." && pwd)"
declare -A TARGET=(
  [nu32]=thumbv7em-none-eabihf [nu40]=thumbv7em-none-eabihf [nu40dk]=thumbv7em-none-eabihf
  [nu53]=thumbv8m.main-none-eabihf [nu95]=thumbv8m.main-none-eabihf [nu54]=thumbv8m.main-none-eabihf [nu54v]=thumbv8m.main-none-eabihf [nu54vdk]=thumbv8m.main-none-eabihf
  [nu54np]=thumbv8m.main-none-eabihf [nu80dk]=thumbv7em-none-eabihf
)
fail=0
for b in "${!TARGET[@]}"; do
  t=${TARGET[$b]}
  if (cd "$root/crates/nucode" && cargo clippy -q --features "$b" --target "$t" -- -D warnings 2>/tmp/clippy-$b.log) \
     && (cd "$root/examples" && CARGO_TARGET_DIR="target/clippy-$b" cargo clippy -q --examples --features "$b" --target "$t" -- -D warnings 2>>/tmp/clippy-$b.log); then
    echo "ok   $b"
  else
    echo "FAIL $b"; grep -E "^(error|warning)" -A6 /tmp/clippy-$b.log | cut -c1-200 | head -30; fail=1
  fi
done
exit $fail
