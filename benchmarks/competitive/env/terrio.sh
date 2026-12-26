#!/usr/bin/env bash
# Standalone native executable, separate from the identically named Python launcher.
set -euo pipefail
out="${1:?Choose an empty installation directory}"
mkdir -p "$out"
cd "$out"
[[ ! -e terrio && ! -e terrio.tar.gz ]]
name=terrio-cli-v0.15.0-x86_64-unknown-linux-musl
url="https://github.com/opengeos/terrio/releases/download/v0.15.0/$name.tar.gz"
curl --fail --silent --show-error --location --retry 3 "$url" --output terrio.tar.gz
echo '8c787b555c12b94fd822f143c3ed460fb72afe3e1a0a5dd0367214bbef512451  terrio.tar.gz' | sha256sum --check
tar -xzf terrio.tar.gz --strip-components=1 "$name/terrio" "$name/LICENSE" "$name/LICENSE-THIRD-PARTY.md" "$name/NOTICE"
echo '3ff1fe95b88f5e3509ebb03f59316fb5271de467c0b4fe9d7beb9be905fc3485  terrio' | sha256sum --check
test "$(./terrio --version)" = "terrio 0.15.0"
