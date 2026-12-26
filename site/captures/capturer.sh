#!/usr/bin/env bash
# Refait src/captures/*.ansi : pilote le vrai kdvc dans tmux, contre serveur.py (données inventées,
# aucun accès à un vrai kDrive). Besoin : cargo, tmux, python3.
set -euo pipefail
cd "$(dirname "$0")"
cargo build --quiet --manifest-path ../../Cargo.toml
port=18765
tmp=$(mktemp -d)
python3 serveur.py "$port" &
serveur=$!
t() { tmux -L kdvc-captures "$@"; }
trap 't kill-server 2>/dev/null || true; kill $serveur; rm -rf "$tmp"' EXIT

t -f /dev/null new-session -d -x 124 -y 24 "env TERM=tmux-256color TZ=Europe/Paris KDRIVE_TOKEN=demo \
  KDVC_API_URL=http://127.0.0.1:$port XDG_CACHE_HOME=$tmp/cache XDG_DATA_HOME=$tmp/data XDG_CONFIG_HOME=$tmp/config \
  ../../target/debug/kdvc"

# Attend un texte à l'écran, 30 s au plus.
attendre() {
  for _ in $(seq 150); do
    if t capture-pane -p | grep -qF "$1"; then return; fi
    sleep 0.2
  done
  echo "écran attendu introuvable : $1" >&2
  exit 1
}
capturer() { t capture-pane -e -p > "../src/captures/$1.ansi"; }

mkdir -p ../src/captures
attendre 'Scan terminé'
t send-keys 3; attendre 'Top fichiers par'; capturer top
t send-keys Enter; attendre 'Taille courante'; attendre '[ ]'; capturer versions
t send-keys Escape; t send-keys 2; attendre 'Sauvegardes/ '; capturer explorateur
t send-keys c; attendre 'Règle de nettoyage'; t send-keys 5; attendre '◀ 5 ▶'; capturer regle
t send-keys Enter; attendre 'à supprimer dans'; capturer apercu
