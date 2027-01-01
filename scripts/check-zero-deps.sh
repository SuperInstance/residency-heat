#!/usr/bin/env bash
# The zero-dependency gate.
#
# The fleet's law: `residency-heat` ships with ZERO runtime dependencies.
# Dev-dependencies are allowed (the vendored oracle needs serde, serde_json
# and sha2 to compile upstream's file unchanged), but nothing may appear in a
# normal `[dependencies]` table — not in the root manifest, not in a
# target-specific one, not as a build-dependency.
#
# This script FAILS (exit 1) the moment one does. It is run by CI on every
# push and every pull request.
#
# Proof that it fails: add `serde = "1"` to `[dependencies]` in Cargo.toml and
# run this script — it exits 1 and names the violation. Then restore the
# manifest and run it again: it exits 0.
set -euo pipefail
cd "$(dirname "$0")/.."

status=0

# 1. `cargo tree --edges normal` prints the root package plus every runtime
#    dependency edge. Exactly one line means no runtime dependencies.
tree="$(cargo tree --edges normal --prefix none)"
lines="$(printf '%s\n' "$tree" | sed '/^[[:space:]]*$/d' | wc -l | tr -d ' ')"
if [ "$lines" != "1" ]; then
    echo "FAIL: runtime dependencies appeared in the dependency graph:"
    printf '%s\n' "$tree"
    status=1
fi

# 2. No manifest table other than [dev-dependencies] may name a dependency.
offenders="$(awk '
    /^\[/ { section = $0; next }
    /^[[:space:]]*($|#)/ { next }
    { if (section ~ /dependencies\]$/ && section !~ /dev-dependencies\]$/) {
          print "FAIL: " section " declares " $0
      } }
' Cargo.toml)"
if [ -n "$offenders" ]; then
    printf '%s\n' "$offenders"
    status=1
fi

if [ "$status" -ne 0 ]; then
    echo "RESULT: fail=runtime_dependencies"
    exit 1
fi

echo "RESULT: ok=zero_runtime_dependencies"