#!/usr/bin/env python3
"""Faux serveur kDrive (données inventées) pour les captures du site. Écoute sur 127.0.0.1 seulement."""
import json
import random
import re
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlparse

MO, GO, JOUR = 1024**2, 1024**3, 86_400
NOW = int(time.time())
rng = random.Random(7)
files, versions = [], {}
next_id = 100


def add(parent, name, size=0, nb=0, ratio=1.0, kept=()):
    """Ajoute un élément ; `nb` anciennes versions d'environ `size * ratio`, étalées sur 60 jours."""
    global next_id
    next_id += 1
    age = rng.randrange(1, 9)
    modified = NOW - age * JOUR - rng.randrange(40_000)
    olds = [
        {
            "id": next_id * 1000 + nb - i,
            "size": int(size * ratio * rng.uniform(0.9, 1.0)),
            "created_at": NOW - int((age + 1 + i * 48 / max(nb, 1)) * JOUR) - rng.randrange(20_000),
            "keep_forever": i in kept,
        }
        for i in range(nb)
    ]
    versions[next_id] = olds
    files.append({
        "id": next_id, "name": name, "type": "file" if size else "dir", "parent_id": parent,
        "size": size, "last_modified_at": modified, "status": None,
        "version": {"number": nb, "total_size": size + sum(v["size"] for v in olds), "keep_forever": False} if size else None,
    })
    return next_id


compta = add(1, "Comptabilité")
projets = add(1, "Projets")
photos = add(1, "Photos")
sauvegardes = add(1, "Sauvegardes")
documents = add(1, "Documents")
catalogue = add(projets, "Catalogue")
film = add(projets, "Film")
add(sauvegardes, "machine-virtuelle.qcow2", 6 * GO, 14)
add(sauvegardes, "notes-serveur.tar.zst", 1300 * MO, 28)
add(sauvegardes, "coffre.kdbx", 3 * MO, 41)
add(catalogue, "catalogue-2026.indd", 412 * MO, 63, 0.96, kept=(6, 31))
add(catalogue, "couverture.psd", 880 * MO, 22, 0.9)
add(catalogue, "planches-produits.ai", 240 * MO, 37)
add(catalogue, "tarifs.xlsx", 4 * MO, 58)
add(film, "montage-final.mp4", 3 * GO, 6, 0.95)
add(film, "montage.kdenlive", 9 * MO, 72)
add(compta, "compta-2026.ods", 18 * MO, 88, 0.97)
add(compta, "factures-clients.xlsx", 11 * MO, 46)
add(compta, "budget-previsionnel.xlsx", 2 * MO, 19)
add(documents, "memoire.docx", 64 * MO, 74, 0.8)
add(documents, "presentation-asso.pptx", 155 * MO, 31)
add(documents, "scan-dossier.pdf", 90 * MO, 3)
for annee in range(2018, 2027):
    dossier = add(photos, str(annee))
    for n in range(rng.randrange(500, 1100)):
        add(dossier, f"IMG_{n:04}.jpg", rng.randrange(3 * MO, 14 * MO), int(rng.random() < 0.02))

CHILDREN = {}
for f in files:
    CHILDREN.setdefault(f["parent_id"], []).append(f)


def walk(parent):
    for f in CHILDREN.get(parent, []):
        yield f
        yield from walk(f["id"])


class Handler(BaseHTTPRequestHandler):
    def reply(self, data, **extra):
        body = json.dumps({"result": "success", "data": data, **extra}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        url = urlparse(self.path)
        if url.path == "/1/accounts":
            return self.reply([{"id": 1, "name": "Exemple"}], pages=1)
        if url.path == "/2/drive":
            used = sum(f["version"]["total_size"] for f in files if f["version"])
            return self.reply([{"id": 7, "name": "Mon kDrive", "size": 2 * 1024 * GO, "used_size": used}], pages=1)
        if m := re.fullmatch(r"/3/drive/7/files/(\d+)/versions", url.path):
            return self.reply(versions[int(m[1])], page=1, pages=1)
        if m := re.fullmatch(r"/3/drive/7/files/(\d+)/files", url.path):
            deep = "depth=unlimited" in url.query
            return self.reply(list(walk(int(m[1])) if deep else CHILDREN.get(int(m[1]), [])), has_more=False)
        self.send_error(404)

    def do_DELETE(self):
        self.reply(True)

    def log_message(self, *args):
        pass


if __name__ == "__main__":
    ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), Handler).serve_forever()
