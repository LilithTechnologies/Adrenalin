#!/bin/sh
set -eu

main() {
  repo=${ADRENALIN_REPO:-LilithTechnologies/Adrenalin}
  channel=${ADRENALIN_CHANNEL:-}
  dir=${ADRENALIN_DIR:-$HOME/.local/bin}
  releases=https://github.com/$repo/releases
  colors

  printf '\n  %sadrenalin%s %sinstaller%s\n\n' "$pink" "$off" "$dim" "$off"
  for arg in "$@"; do
    case $arg in
      --canary) channel=canary ;;
      --stable) channel=stable ;;
      *) fail "Unknown option $arg. The options are --stable and --canary." ;;
    esac
  done
  case $channel in
    '' | stable | canary) ;;
    *) fail "Unknown channel $channel. The channels are stable and canary." ;;
  esac
  command -v curl > /dev/null || fail "This installer needs curl."
  case $(uname -s) in
    Linux) system=unknown-linux-musl ;;
    Darwin) system=apple-darwin ;;
    *) fail "This script is for Linux and macOS. On Windows, use install.ps1." ;;
  esac
  case $(uname -m) in
    x86_64 | amd64) cpu=x86_64 ;;
    arm64 | aarch64) cpu=aarch64 ;;
    *) fail "There is no build for $(uname -m) processors." ;;
  esac

  file=adrenalin-$cpu-$system
  temp=$(mktemp -d)
  trap 'rm -rf "$temp"' EXIT
  wanted=${channel:-stable}
  if ! get "$(latest "$wanted")/VERSION" VERSION; then
    if [ -z "$channel" ]; then
      step "$yellow" '!' "No stable release yet, using the latest canary build"
      get "$(latest canary)/VERSION" VERSION || fail "There is no canary release yet either."
    elif [ "$wanted" = stable ]; then
      fail "There is no stable release yet. Use --canary for the latest canary build."
    else
      fail "There is no canary release yet."
    fi
  fi

  version=$(cat "$temp/VERSION")
  step "$blue" '>' "Downloading $version"
  get "$releases/download/v$version/$file" "$file" && get "$releases/download/v$version/SHA256SUMS" SHA256SUMS ||
    fail "Release $version has no build for this system."
  want=$(sed -n "s/^\([0-9a-f]*\) [ *]$file\$/\1/p" "$temp/SHA256SUMS")
  got=$(if command -v sha256sum > /dev/null; then sha256sum "$temp/$file"; else shasum -a 256 "$temp/$file"; fi | sed 's/^\\*\([0-9a-f]*\).*/\1/')
  if [ -z "$want" ] || [ "$want" != "$got" ]; then
    fail "The download is damaged, so nothing was installed. Please try again."
  fi
  step "$green" '+' "Checksum matches"

  mkdir -p "$dir"
  chmod 755 "$temp/$file"
  mv "$temp/$file" "$dir/adrenalin"
  step "$green" '+' "Installed to $dir/adrenalin"
  case :$PATH: in
    *":$dir:"*) ;;
    *)
      step "$yellow" '!' "$dir is not on your PATH. Add this line to your shell profile:"
      printf '\n      export PATH="%s:$PATH"\n' "$dir"
      ;;
  esac
  printf '\n  Try it: %sadrenalin scan .%s\n\n' "$blue" "$off"
}

latest() {
  case $1 in
    stable) echo "$releases/latest/download" ;;
    canary) echo "$releases/download/channel-canary" ;;
  esac
}

get() {
  code=0
  curl -fsSL --proto '=https' --retry 2 -o "$temp/$2" "$1" 2> "$temp/error" || code=$?
  case $code in
    0) return 0 ;;
    22) if grep -q 404 "$temp/error"; then return 1; fi ;;
  esac
  fail "Could not reach GitHub. Check your connection and try again.
    $(tail -n 1 "$temp/error")"
}

colors() {
  pink='' blue='' green='' yellow='' red='' dim='' off=''
  if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
    esc=$(printf '\033')
    pink="$esc[1;35m" blue="$esc[36m" green="$esc[32m" yellow="$esc[33m" red="$esc[31m" dim="$esc[2m" off="$esc[0m"
  fi
}

step() {
  printf '  %s%s%s %s\n' "$1" "$2" "$off" "$3"
}

fail() {
  step "$red" x "$1" >&2
  echo >&2
  exit 1
}

main "$@"
