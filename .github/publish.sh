#!/usr/bin/env bash
set -euo pipefail

channel=$GITHUB_REF_NAME
notes=$RUNNER_TEMP/notes.md

if [ "$channel" = canary ]; then
  previous=$(git tag -l 'v[0-9]*' | sort -V | tail -1)
  kind=--prerelease
else
  previous=$(git tag -l 'v[0-9]*' | grep -vF -- - | sort -V | tail -1 || true)
  kind=--latest
fi
git log --no-merges --format='- %s' ${previous:+"$previous..HEAD"} | head -100 > "$notes" || true

gh release create "v$VERSION" dist/* --target "$GITHUB_SHA" --title "v$VERSION" --notes-file "$notes" "$kind"

gh release view channel-canary > /dev/null 2>&1 ||
  gh release create channel-canary --prerelease --target "$GITHUB_SHA" --title "Canary channel" \
    --notes "Points canary installs at the newest build. Download a numbered release instead."
gh release upload channel-canary dist/program.json dist/VERSION --clobber
