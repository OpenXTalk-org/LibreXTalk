#!/bin/bash
# Run the tests that stay off the network, and show only what matters:
#   tools/check.sh          everything, as CI does, but for Chrome and sockets
#   tools/check.sh quick    format, then the engine and stack file tests
# The full output is in target/check.log.
cd "$(dirname "$0")/.." || exit 1
mkdir -p target
log=target/check.log

# run <what> <command...>: quiet when it works, else the errors and stop.
run() {
  local what=$1
  shift
  if ! "$@" > "$log" 2>&1; then
    echo "FAILED: $what"
    grep -E "^error|panicked at|^✖|^Diff in" -A12 "$log" | cut -c1-400 | head -100
    exit 1
  fi
  grep -E "[1-9][0-9]* passed|^ℹ pass" "$log"
}

if [ "$1" = quick ]; then
  cargo fmt --all
  run "the tests" cargo test -p xt-core -p xt-stackfile -p xt-mhc-stak --no-fail-fast
  exit
fi
run "formatting (cargo fmt --all)" cargo fmt --all -- --check
run "clippy" cargo clippy --workspace --all-targets -- -D warnings
run "the tests" cargo test --workspace --no-fail-fast
run "the web engine" cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
run "the page's tests" node --test web/test.mjs web/backend.test.mjs web/bundle.test.mjs web/dictionary.test.mjs crates/xt-wasm/js/test.mjs
echo "ALL GOOD"
