#!/usr/bin/env bash
# Does this change need the macOS jobs? macOS runners are scarce (GitHub
# often gives up on a macOS job after about 15 minutes with no runner), so
# the macOS jobs run only for changes that are about macOS. Prints
# `macos=true` or `macos=false` (append it to $GITHUB_OUTPUT).
#
# The change needs macOS when:
# - the run was started by hand (workflow_dispatch), or a pull request
#   carries the `macos` label (MACOS_LABEL=true);
# - it changes a macOS-specific file (MACOS_PATHS below); or
# - a changed line of code (not docs or Markdown) mentions something only
#   macOS has (MACOS_WORDS below).
#
# Usage: needs-macos.sh <base sha> <head sha>
set -euo pipefail
base="${1:-}"
head="${2:-HEAD}"

say() { echo "macos=$1"; echo "needs-macos: $2" >&2; }

if [ "${EVENT_NAME:-}" = "workflow_dispatch" ]; then say true "started by hand"; exit 0; fi
if [ "${MACOS_LABEL:-false}" = "true" ]; then say true "the pull request has the macos label"; exit 0; fi
# A new branch pushed, or no earlier commit to compare with: nothing to go on.
if [ -z "$base" ] || [ "$base" = "0000000000000000000000000000000000000000" ] \
  || ! git cat-file -e "$base^{commit}" 2>/dev/null; then
  say false "no base commit to compare with"; exit 0
fi

MACOS_PATHS='^(crates/xt-cli/src/system_colors\.rs|apps/xt-app/|tools/standalone\.mjs)'
MACOS_WORDS='target_os *= *"macos"|target_vendor *= *"apple"|osascript|NSColor|NSView|NSWindow|WKWebView|AppKit|Info\.plist|\.app/Contents|codesign|notariz|sw_vers|defaults read'

changed=$(git diff --name-only "$base" "$head")
# (No `grep -q` or `head` after a pipe: stopping early kills the writer
# with SIGPIPE, which pipefail would count as no match.)
hit=$(grep -E -m1 "$MACOS_PATHS" <<<"$changed" || true)
if [ -n "$hit" ]; then
  say true "changes $hit"; exit 0
fi
# Changed lines of code only: docs talk about macOS all the time.
# This script is left out: its word list names those things itself.
lines=$(git diff -U0 "$base" "$head" -- . ':(exclude)docs/**' ':(exclude)*.md' \
  ':(exclude).github/scripts/needs-macos.sh' | grep -E '^[+-][^+-]' || true)
if grep -Ei "$MACOS_WORDS" <<<"$lines" >/dev/null; then
  say true "a changed line mentions macOS-only code"; exit 0
fi
say false "nothing macOS-specific changed"
