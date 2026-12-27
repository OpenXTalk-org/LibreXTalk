#!/usr/bin/env bash
# Does this change get GitHub's macOS jobs? Those runners are scarce (GitHub
# often gives up on a macOS job after about 15 minutes with no runner), and
# the maintainer has a Mac, so changes about macOS are tested there, with
# `tools/check.sh mac`, before they are merged (maintainer, 2026-12-26).
# Prints `macos=true` or `macos=false` (append it to $GITHUB_OUTPUT).
#
# GitHub's macOS jobs run only when asked for: the run was started by hand
# (workflow_dispatch), or the pull request carries the `macos` label
# (MACOS_LABEL=true), as for something that depends on the macOS version.
#
# For a change about macOS without them, it leaves a warning on the run to
# test it on a Mac: one that changes a macOS-specific file (MACOS_PATHS
# below), or whose changed lines of code (not docs or Markdown) mention
# something only macOS has (MACOS_WORDS below).
#
# Usage: needs-macos.sh <base sha> <head sha>
set -euo pipefail
base="${1:-}"
head="${2:-HEAD}"

say() { echo "macos=$1"; echo "needs-macos: $2" >&2; }
on_a_mac() { say false "$1"; echo "::warning::This change is about macOS ($1): run tools/check.sh mac on a Mac before merging" >&2; }

if [ "${EVENT_NAME:-}" = "workflow_dispatch" ]; then say true "started by hand"; exit 0; fi
if [ "${MACOS_LABEL:-false}" = "true" ]; then say true "the pull request has the macos label"; exit 0; fi
# A new branch pushed, or no earlier commit to compare with: nothing to go on.
if [ -z "$base" ] || [ "$base" = "0000000000000000000000000000000000000000" ] \
  || ! git cat-file -e "$base^{commit}" 2>/dev/null; then
  say false "no base commit to compare with"; exit 0
fi

MACOS_PATHS='^(crates/xt-cli/src/system_colors\.rs|crates/xt-speech/src/apple\.rs|apps/xt-app/|tools/standalone\.mjs)'
MACOS_WORDS='target_os *= *"macos"|target_vendor *= *"apple"|osascript|NSColor|NSView|NSWindow|WKWebView|AppKit|Info\.plist|\.app/Contents|codesign|notariz|sw_vers|defaults read'

changed=$(git diff --name-only "$base" "$head")
# (No `grep -q` or `head` after a pipe: stopping early kills the writer
# with SIGPIPE, which pipefail would count as no match.)
hit=$(grep -E -m1 "$MACOS_PATHS" <<<"$changed" || true)
if [ -n "$hit" ]; then
  on_a_mac "changes $hit"; exit 0
fi
# Changed lines of code only: docs talk about macOS all the time.
# This script is left out: its word list names those things itself.
lines=$(git diff -U0 "$base" "$head" -- . ':(exclude)docs/**' ':(exclude)*.md' \
  ':(exclude).github/scripts/needs-macos.sh' | grep -E '^[+-][^+-]' || true)
if grep -Ei "$MACOS_WORDS" <<<"$lines" >/dev/null; then
  on_a_mac "a changed line mentions macOS-only code"; exit 0
fi
say false "nothing macOS-specific changed"
