#!/usr/bin/env bash
# Called by semantic-release (prepare step): bash scripts/bump-version.sh <version>
set -euo pipefail
v="${1:?usage: bump-version.sh <version>}"
# first `version = "..."` in Cargo.toml is the [package] one
sed -i "0,/^version = \".*\"/s//version = \"$v\"/" Cargo.toml
# keep Cargo.lock in sync without needing cargo or the network
perl -0pi -e "s/(name = \"poole\"\nversion = \")[^\"]*/\${1}$v/" Cargo.lock
grep -q "^version = \"$v\"" Cargo.toml
grep -A1 '^name = "poole"$' Cargo.lock | grep -q "version = \"$v\""
