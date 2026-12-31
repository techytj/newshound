#!/usr/bin/env bash
# Put the web version into the folder of a GitHub Pages site, ready to look over and push:
#   packaging/web/publish.sh ~/opencode/techytj/nana
# Only the built game goes there. Saved games stay in each player's own browser.
set -euo pipefail
cd "$(dirname "$0")/../.."
TO=${1:?which folder?}
[ -d "$(dirname "$TO")/.git" ] || { echo "$(dirname "$TO") is not a git repository"; exit 1; }
packaging/build-web.sh >/dev/null
if grep -qaE "$HOME|\.local\.[a-z]|10\.[0-9]+\.[0-9]+\.[0-9]+" -r target/web; then echo "something private is in target/web"; exit 1; fi
mkdir -p "$TO"
rsync -a --delete target/web/ "$TO/"
echo "$TO: $(du -sh "$TO" | cut -f1), version $(sed -n 's/.*"version": *"\([^"]*\)".*/\1/p' target/web/edition.json)"
