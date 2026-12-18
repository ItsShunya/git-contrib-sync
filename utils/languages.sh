#!/usr/bin/env bash
# Rebuilds src/languages.txt from GitHub's Linguist. Run it with:
#   nix shell nixpkgs#yq-go -c utils/languages.sh
set -euo pipefail
cd "$(dirname "$0")/.."

url=https://raw.githubusercontent.com/github-linguist/linguist/main/lib/linguist/languages.yml
yml=$(curl -sSfL "$url")

# Lowercase, without the dot, one per line.
extensions() {
    yq "$1" <<<"$yml" | sed 's/^\.//' | tr '[:upper:]' '[:lower:]' | sort -u
}

# The language bar only counts programming and markup. Extensions that
# mainly mean data or prose, like .md or .sql, are left out.
comm -23 \
    <(extensions '.[] | select(.type == "programming" or .type == "markup") | .extensions[]') \
    <(extensions '.[] | select((.type == "data" or .type == "prose") and .extensions) | .extensions[0]') \
    >src/languages.txt
