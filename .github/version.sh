#!/usr/bin/env bash
set -euo pipefail

channel=$1
stable=$(git tag -l 'v[0-9]*' | grep -vF -- - | sort -V | tail -1 || true)

quiet() {
  local subject
  while IFS= read -r subject; do
    [[ $subject =~ ^(docs|ci|chore|test|style)(\(.*\))?: ]] || return 1
  done < <(git log --no-merges --format=%s "$1..HEAD")
}

if [ -z "$stable" ]; then
  next=0.1.0
else
  IFS=. read -r major minor patch <<<"${stable#v}"
  log=$(git log --no-merges --format=%B "$stable..HEAD")
  if quiet "$stable"; then
    exit 0
  elif grep -qE '^[a-z]+(\(.*\))?!:|^BREAKING CHANGE' <<<"$log"; then
    if [ "$major" = 0 ]; then next=0.$((minor + 1)).0; else next=$((major + 1)).0.0; fi
  elif grep -qE '^feat(\(.*\))?:' <<<"$log"; then
    next=$major.$((minor + 1)).0
  else
    next=$major.$minor.$((patch + 1))
  fi
fi

if [ "$channel" = canary ]; then
  last=$(git tag -l "v$next-canary.*" | sort -V | tail -1)
  if [ -n "$last" ] && quiet "$last"; then
    exit 0
  fi
  next=$next-canary.$((${last##*.} + 1))
fi
echo "$next"
