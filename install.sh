#!/bin/sh
set -eu

main() {
  repo=${ADRENALIN_REPO:-LilithTechnologies/Adrenalin}
  channel=${ADRENALIN_CHANNEL:-stable}
  dir=${ADRENALIN_DIR:-$HOME/.local/bin}
  releases=https://github.com/$repo/releases

  case $(uname -s) in
    Linux) system=unknown-linux-musl ;;
    Darwin) system=apple-darwin ;;
    *) fail "this script is for Linux and macOS, on Windows use install.ps1" ;;
  esac
  case $(uname -m) in
    x86_64 | amd64) cpu=x86_64 ;;
    arm64 | aarch64) cpu=aarch64 ;;
    *) fail "there is no build for $(uname -m)" ;;
  esac
  case $channel in
    stable) latest=$releases/latest/download ;;
    canary) latest=$releases/download/channel-canary ;;
    *) fail "the channels are stable and canary" ;;
  esac

  file=adrenalin-$cpu-$system
  temp=$(mktemp -d)
  trap 'rm -rf "$temp"' EXIT
  version=$(get "$latest/VERSION") || fail "there is no $channel release yet"
  say "installing adrenalin $version"
  get "$releases/download/v$version/$file" > "$temp/$file" || fail "cannot download $file"
  get "$releases/download/v$version/SHA256SUMS" | grep " $file\$" > "$temp/sums" || fail "cannot download the checksums"
  (cd "$temp" && if command -v sha256sum > /dev/null; then sha256sum -c sums; else shasum -a 256 -c sums; fi) > /dev/null || fail "the download is damaged"

  mkdir -p "$dir"
  chmod 755 "$temp/$file"
  mv "$temp/$file" "$dir/adrenalin"
  say "installed to $dir/adrenalin"
  case :$PATH: in
    *":$dir:"*) say "try: adrenalin scan ." ;;
    *) say "add $dir to your PATH, then try: adrenalin scan ." ;;
  esac
}

get() {
  curl -fsSL --proto '=https' "$1"
}

say() {
  printf '  %s\n' "$1"
}

fail() {
  printf '  error: %s\n' "$1" >&2
  exit 1
}

main
