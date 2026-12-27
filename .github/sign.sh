#!/usr/bin/env bash
set -euo pipefail

key=$(mktemp)
trap 'rm -f "$key" "$key".*' EXIT
seed=$(tr -d '[:space:]' <<<"$SECRET")
[[ $seed =~ ^[0-9a-f]{64}$ ]] || { echo "::error::ADRENALIN_RELEASE_KEY is not a key made by keygen"; exit 1; }
printf '%b' "$(sed 's/../\\x&/g' <<<"302e020100300506032b657004220420$seed")" > "$key.der"
openssl pkey -inform DER -in "$key.der" -out "$key"

hex() {
  od -An -v -tx1 | tr -d ' \n'
}

sign() {
  openssl pkeyutl -sign -rawin -inkey "$key" -in "$1" -out "$key.sig"
  hex < "$key.sig"
}

case $1 in
  public)
    openssl pkey -in "$key" -pubout -outform DER | tail -c 32 | hex
    ;;
  program)
    version=$2 dir=$3 files=
    for path in "$dir"/adrenalin-*; do
      file=${path##*/} target=${path##*/adrenalin-}
      size=$(wc -c < "$path" | tr -d ' ')
      files+=$(printf ',"%s":{"file":"%s","size":%s,"signature":"%s"}' "${target%.exe}" "$file" "$size" "$(sign "$path")")
    done
    printf '{"version":"%s","files":{%s}}' "$version" "${files#,}" > "$key.body"
    printf '{"body":"%s","signature":"%s"}\n' "$(sed 's/"/\\"/g' "$key.body")" "$(sign "$key.body")" > "$dir/program.json"
    echo "$version" > "$dir/VERSION"
    (cd "$dir" && sha256sum adrenalin-* > SHA256SUMS)
    ;;
esac
