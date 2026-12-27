#!/bin/sh
# Install an unpacked, locally trusted test package alongside other Buddy games.
set -eu
cd "$(dirname "$0")"
case "$(uname -s)" in
  Darwin) data="$HOME/Library/Application Support/io.Buddy.Buddy" ;;
  Linux) data="${XDG_DATA_HOME:-$HOME/.local/share}/buddy" ;;
  *) echo "Unsupported platform" >&2; exit 1 ;;
esac
base="${BUDDY_DATA_DIR:-$data/platform-v1}/plugins/hades2"
version=$(./hades2-buddy --buddy-plugin-info | sed -n 's/.*"version":"\([0-9][0-9a-z.-]*\)".*/\1/p')
test -n "$version"
mkdir -p "$base"
if test -e "$base/$version"; then
  echo "Already installed at $base/$version" >&2
  exit 1
fi
stage=$(mktemp -d "$base/.install-XXXXXX")
cp -R manifest.json buddy-*.json buddy-*.png buddy-*.css buddy-*.ttf licenses README.md CHANGELOG.md hades2-buddy "$stage/"
if test -d observer; then cp -R observer "$stage/"; fi
if test -f hades2-vision; then cp hades2-vision "$stage/"; fi
"$stage/hades2-buddy" --buddy-plugin-info
mv "$stage" "$base/$version"
marker=$(mktemp "$base/.active-XXXXXX")
printf '%s' "$version" > "$marker"
mv "$marker" "$base/active"
echo "Installed Hades II for Buddy in $base/$version"

