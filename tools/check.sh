#!/bin/bash
# Run the tests that stay off the network, and show only what matters:
#   tools/check.sh          everything, as CI does, but for Chrome and sockets
#   tools/check.sh quick    format, then the engine and stack file tests
#   tools/check.sh mac      on a Mac, what GitHub's macOS jobs would run: the
#                           Rust tests and the native app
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
  # A build has no such lines, which isn't a failure.
  grep -E "[1-9][0-9]* passed|^ℹ pass" "$log" || true
}

if [ "$1" = quick ]; then
  cargo fmt --all
  run "the tests" cargo test -p xt-core -p xt-stackfile -p xt-mhc-stak --no-fail-fast
  exit
fi
if [ "$1" = mac ]; then
  [ "$(uname)" = Darwin ] || { echo "This needs a Mac."; exit 1; }
  # The app builds in a folder of its own, so it goes beside the rest.
  (
    log=target/check-app.log
    app=apps/xt-app/Cargo.toml
    run "the app's clippy" cargo clippy --locked --manifest-path "$app" --all-targets -- -D warnings
    run "the app's tests" cargo test --locked --manifest-path "$app"
    run "the app" cargo build --locked --release --manifest-path "$app"
  ) &
  app_checks=$!
  run "the build" cargo build --locked --workspace --all-targets
  run "the tests" cargo test --locked --workspace --no-fail-fast
  run "the web engine" cargo build --locked -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
  wait "$app_checks" || exit 1
  run "a stack as an app" node tools/standalone.mjs --native apps/xt-app/tests/hello.xtstack.html target/Hello.app
  echo "ALL GOOD on macOS $(sw_vers -productVersion)"
  exit
fi
run "formatting (cargo fmt --all)" cargo fmt --all -- --check
run "clippy" cargo clippy --workspace --all-targets -- -D warnings
run "the tests" cargo test --workspace --no-fail-fast
run "the web engine" cargo build -p xt-wasm --profile wasm-release --target wasm32-unknown-unknown
run "the sound bank player" cargo build -p xt-synth --profile wasm-release --target wasm32-unknown-unknown
run "the page's tests" node --test web/test.mjs web/backend.test.mjs web/bundle.test.mjs web/dictionary.test.mjs crates/xt-wasm/js/test.mjs
echo "ALL GOOD"
