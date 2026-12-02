#!/usr/bin/env sh
# Publishes a release and its files on the forge, where kit downloads from.
# Usage: FORGE_TOKEN=... sh scripts/forge-release.sh <tag> <notes-file> <file>...
# The tag must already be on the forge. Running it again uploads only the missing files.
set -eu

FORGE="${FORGE_URL:-https://forge.facile.studio}"
REPO="${FORGE_REPO:-FacileStudio/kit}"
API="$FORGE/api/v1/repos/$REPO"

tag="${1:?usage: forge-release.sh <tag> <notes-file> <file>...}"
notes="${2:?usage: forge-release.sh <tag> <notes-file> <file>...}"
shift 2
: "${FORGE_TOKEN:?FORGE_TOKEN is not set}"

auth() {
  printf 'Authorization: token %s' "$FORGE_TOKEN"
}

curl -fsS -o /dev/null -H "$(auth)" "$API/tags/$tag" ||
  { echo "tag $tag is not on the forge: push it first" >&2; exit 1; }

release="$(curl -fsS -H "$(auth)" "$API/releases/tags/$tag" 2>/dev/null || true)"
if [ -z "$release" ]; then
  pre=false
  case "$tag" in *-*) pre=true ;; esac
  body="$(jq -n --arg tag "$tag" --rawfile notes "$notes" --argjson pre "$pre" \
    '{tag_name: $tag, name: $tag, body: $notes, prerelease: $pre}')"
  release="$(curl -fsS -X POST -H "$(auth)" -H 'Content-Type: application/json' \
    -d "$body" "$API/releases")"
fi
id="$(printf '%s' "$release" | jq -r '.id')"
have="$(printf '%s' "$release" | jq -r '.assets[]?.name')"

for file in "$@"; do
  name="$(basename "$file")"
  if printf '%s\n' "$have" | grep -qxF "$name"; then
    echo "$name already published"
    continue
  fi
  curl -fsS -o /dev/null -X POST -H "$(auth)" \
    -F "attachment=@$file" "$API/releases/$id/assets?name=$name"
  echo "$name published"
done
