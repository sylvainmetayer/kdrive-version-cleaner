#!/usr/bin/env bash
# Refait docs/kdvc.gif (README, listes d'outils) depuis src/captures/*.ansi. À relancer après
# capturer.sh. Besoin : node, firefox, ffmpeg.
set -euo pipefail
cd "$(dirname "$0")/.."
sortie=$PWD/../docs/kdvc.gif
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
n=0
for nom in explorateur top versions regle apercu; do
  n=$((n + 1))
  node --input-type=module -e '
    import { readFileSync } from "node:fs";
    import { ansi } from "./rendu.js";
    const css = (nom) => readFileSync(`src/assets/${nom}.css`, "utf8").replaceAll("url(\"/fonts/", `url("file://${process.cwd()}/src/fonts/`);
    const ecran = ansi(readFileSync(`src/captures/${process.argv[1]}.ansi`, "utf8"));
    console.log(`<!doctype html><meta charset="utf-8"><style>${["tokens", "base", "style"].map(css).join("\n")}
      body { margin: 0; background: var(--color-graphite); }
      pre { margin: 0; padding: 20px; font: 16px/20px "JetBrains Mono"; color: var(--color-graphite-ink); }
    </style><div class="ecran graphite"><pre>${ecran}</pre></div>`);
  ' "$nom" > "$tmp/$n.html"
  MOZ_HEADLESS=1 firefox --headless --no-remote --profile "$(mktemp -d -p "$tmp")" --window-size 1232,520 \
    --screenshot "$tmp/$n.png" "file://$tmp/$n.html" 2>/dev/null
done
mkdir -p "$(dirname "$sortie")"
# Trois secondes par écran, palette commune : le texte reste net et le fichier petit.
ffmpeg -loglevel error -y -framerate 1/3 -i "$tmp/%d.png" \
  -vf 'split[a][b];[a]palettegen=max_colors=64[p];[b][p]paletteuse=dither=none' "$sortie"
