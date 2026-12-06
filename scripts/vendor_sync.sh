#!/usr/bin/env bash
# Copy the A2UI v1.0 spec, basic catalog (v1) and licence from
# a2ui-project/a2ui at <commit> into vendor/a2ui; record it in vendor/UPSTREAM.
# Usage: bash scripts/vendor_sync.sh <commit>
set -euo pipefail
cd "$(dirname "$0")/.."
COMMIT="${1:?usage: vendor_sync.sh <commit>}"
REPO="https://github.com/a2ui-project/a2ui"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

git -C "$TMP" init -q
git -C "$TMP" remote add origin "$REPO"
git -C "$TMP" fetch -q --depth 1 origin "$COMMIT"
git -C "$TMP" checkout -q FETCH_HEAD
FULL="$(git -C "$TMP" rev-parse HEAD)"

DEST="vendor/a2ui"
rm -rf "$DEST"
mkdir -p "$DEST/specification/v1_0" "$DEST/catalogs/basic"
for d in docs json test; do
  cp -R "$TMP/specification/v1_0/$d" "$DEST/specification/v1_0/$d"
done
cp -R "$TMP/catalogs/basic/v1" "$DEST/catalogs/basic/v1"
cp "$TMP/LICENSE" "$DEST/LICENSE"

cat > vendor/UPSTREAM <<EOT
repository: $REPO
commit: $FULL
synced: $(date -u +%Y-%m-%d)
paths: specification/v1_0/{docs,json,test}, catalogs/basic/v1, LICENSE
EOT
echo "vendor: $(find "$DEST" -type f | wc -l) files from $FULL"
