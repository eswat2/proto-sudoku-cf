#!/usr/bin/env bash
# Rebuilds blood/puzzle.wasm, which is kept in git because Blood is pre-alpha
# and hard to install. Needs Blood 0.0.28 (https://github.com/anomalyco/blood):
#
#   BLOOD=/path/to/blood bash scripts/build-blood.sh
#
# Then compare it with the Rust version: node scripts/check-engines.mjs
set -euo pipefail
cd "$(dirname "$0")/../blood"
BLOOD="${BLOOD:-blood}"
# Blood refuses a cache inside a git checkout.
export BLOOD_CACHE_DIR="${BLOOD_CACHE_DIR:-$(cd "${TMPDIR:-/tmp}" && pwd -P)/proto-sudoku-blood-cache}"
# The linker that comes with Rust works for wasm.
export BLOOD_WASM_LD="${BLOOD_WASM_LD:-$(find "$(rustc --print sysroot)" -path '*gcc-ld/wasm-ld' | head -1)}"
mkdir -p "$BLOOD_CACHE_DIR"
"$BLOOD" check
"$BLOOD" test
"$BLOOD" build . --target wasm32-unknown-unknown --emit cdylib -o puzzle.wasm
