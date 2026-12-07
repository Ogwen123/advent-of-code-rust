#!/usr/bin/env bash
# gen-cargo.sh - regenerates Cargo.toml from every main_old found under this folder

cd "$(dirname "${BASH_SOURCE[0]}")" || exit 1

# ---- Edit these as needed ----
header='[package]
name = "aoc"
version = "0.1.0"
edition = "2021"'

dependencies='[dependencies]
# regex = "1"
# itertools = "0.13"'
# ------------------------------

{
  printf '%s\n' "$header"

  count=0
  while IFS= read -r f; do
    f="${f#./}"                      # strip leading ./
    dir="$(dirname "$f")"
    name="${dir//\//-}"              # slashes -> dashes
    name="${name// /_}"              # spaces -> underscores
    printf '\n[[bin]]\nname = "%s"\npath = "%s"\n' "$name" "$f"
    count=$((count + 1))
  done < <(find . -name main.rs -not -path '*/target/*' -not -path '*/.git/*' | sort)

  printf '\n%s\n' "$dependencies"
} > Cargo.toml

echo "Wrote Cargo.toml with $(grep -c '^\[\[bin\]\]' Cargo.toml) bin entries."
