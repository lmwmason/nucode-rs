#!/usr/bin/env bash
# Tests the HIL harness itself with a fake probe-rs; touches no hardware.
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT

fail() { echo "harness test failed: $*" >&2; exit 1; }

out="$("$here/run.sh" 2>&1)" && fail "ran without a board"
case "$out" in *NUCODE_HIL_BOARD*) ;; *) fail "missing-board message: $out" ;; esac
out="$(NUCODE_HIL_BOARD=nu40dk "$here/run.sh" 2>&1)" && fail "ran without authorization"
case "$out" in *NUCODE_HIL_AUTHORIZED*) ;; *) fail "missing-auth message: $out" ;; esac

printf '#!/bin/sh\nfor i in 0 1 2 3 4; do echo "tick $i at ms"; done\necho "long delay timed out: true"\n' >"$tmp/good"
printf '#!/bin/sh\necho "tick 0 at ms"\n' >"$tmp/bad"
chmod +x "$tmp/good" "$tmp/bad"
touch "$tmp/fake.elf"

NUCODE_HIL_BOARD=nu40dk NUCODE_HIL_AUTHORIZED=yes NUCODE_PROBE_RS="$tmp/good" NUCODE_HIL_ELF="$tmp/fake.elf" "$here/run.sh" | grep -q "HIL PASS" || fail "good log should pass"
if NUCODE_HIL_BOARD=nu40dk NUCODE_HIL_AUTHORIZED=yes NUCODE_PROBE_RS="$tmp/bad" NUCODE_HIL_ELF="$tmp/fake.elf" "$here/run.sh" >/dev/null 2>&1; then fail "bad log should fail"; fi
echo "harness ok"
