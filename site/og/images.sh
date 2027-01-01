#!/bin/sh
# Refait src/og/*.png (1200x630) : une image de partage par page, avec son h1. Besoin : firefox, python3.
set -eu
cd "$(dirname "$0")/.."
python3 -m http.server 18444 --bind 127.0.0.1 >/dev/null 2>&1 &
srv=$!
trap 'kill $srv' EXIT
sleep 1
mkdir -p src/og
for page in src/index.njk src/guides/*.md src/en/index.njk src/en/*.md; do
  nom=$(basename "${page%.*}")
  [ "$page" = src/index.njk ] && nom=accueil
  [ "$page" = src/en/index.njk ] && nom=en
  titre=$(sed -n 's/^h1: //p' "$page" | python3 -c 'import sys, urllib.parse; print(urllib.parse.quote(sys.stdin.read().strip().replace("\x27", "’")))')
  profil=$(mktemp -d)
  MOZ_HEADLESS=1 firefox --headless --no-remote --profile "$profil" --window-size 1200,630 \
    --screenshot "$PWD/src/og/$nom.png" "http://127.0.0.1:18444/og/carte.html?titre=$titre" 2>/dev/null
  rm -rf "$profil"
done
