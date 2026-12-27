# AGENTS.md

Guide pour les agents de code (Claude Code, Codex, Copilot…) travaillant sur ce dépôt.

## Projet

`kdvc` est une TUI Rust (ratatui) qui affiche l'espace occupé par les anciennes versions des fichiers d'un kDrive Infomaniak et permet de les supprimer en sécurité. Le binaire est mono-utilisateur et local. Il n'a pas de serveur et ne parle qu'à l'API Infomaniak.

- Rust **edition 2024**, **MSRV 1.89** (`rust-version` dans `Cargo.toml`, vérifiée en CI ; Renovate ne touche pas à cette entrée `toolchain`, règle dédiée dans `renovate.json`). Pas de fonctionnalité plus récente sans relever la MSRV partout : `Cargo.toml`, le job MSRV de `ci.yml` (entrée `toolchain`), le badge et les prérequis du README et ce fichier.
- Langue : l'interface, les messages d'erreur, les commentaires et les commits sont **en français**.

## Commandes

```sh
cargo build                         # debug
cargo test                          # tests unitaires (inline) + tests/api.rs (wiremock)
cargo clippy --all-targets          # doit rester sans warning (CI : RUSTFLAGS=-D warnings)
cargo fmt --all                     # formatage obligatoire (vérifié en CI)
cargo deny check                    # failles, licences, sources (deny.toml)
cargo run -- --drive <id|nom> --rescan
```

Variables d'environnement :
- `KDRIVE_TOKEN` : token API Infomaniak (scope drive). Sinon, il est lu dans `~/.config/kdvc/token`.
- `KDVC_ACCOUNT_ID` (ou `--account`) : comptes dont les drives sont listés. Sinon, ils sont lus via `/1/accounts`, ce qui demande le scope `accounts`.
- `KDVC_API_URL` : URL de base de l'API, pour pointer vers un serveur de test.
- `XDG_CACHE_HOME` et `XDG_DATA_HOME` : permettent d'isoler le cache SQLite (`<cache>/kdvc/cache.db`) et le journal (`<data>/kdvc/journal.db`) pendant les essais.

Ne jamais lancer de suppression contre un vrai drive pendant un développement. Pour un essai de bout en bout, utilisez un faux serveur HTTP via `KDVC_API_URL`, et pilotez la TUI dans `tmux` (`send-keys` / `capture-pane`).

## Architecture (`src/`)

| Fichier | Rôle |
|---|---|
| `main.rs` | CLI (clap), chargement du token, liste des drives, boucle d'événements (`tokio::select!` entre crossterm, canal `AppEvent` et tick) |
| `app.rs` | État de l'application (`App`), onglets, overlays (`Overlay`), gestion du clavier, lancement des tâches de fond |
| `ui.rs` | Rendu ratatui pur (aucune logique métier), formatage (`fmt_size`, `fmt_date`, `fmt_count`) |
| `events.rs` | `AppEvent` : messages des tâches tokio vers la boucle UI |
| `api/` | Client HTTP Infomaniak : rate limiter partagé, retries, pagination. Modèles serde dans `models.rs` |
| `db.rs` | SQLite : cache (arborescence, versions, agrégats par dossier) et journal des suppressions, dans deux fichiers (`DbPaths`) |
| `scanner.rs` | Scan complet du drive (tâche tokio, dossiers de premier niveau en parallèle) |
| `rules.rs` | Sélection des versions à supprimer. **Fonctions pures**, testées |
| `cleaner.rs` | Aperçu (`prepare`) et exécution (`execute`) d'un nettoyage, chargement des versions avec TTL |
| `config.rs` | Chemins (via `directories` : cache, données, configuration) et lecture du token |
| `lib.rs` | Déclaration des modules, `now()` |

Les tâches longues (scan, chargement des versions, aperçu, suppressions) tournent dans `tokio::spawn`. Elles ouvrent leur **propre** connexion SQLite (`Db::open(&db_path)`) et renvoient leurs résultats par `AppEvent`. Le thread UI possède sa connexion dans `App.db`.

## Invariants de sécurité (à ne jamais casser)

1. **La version courante n'est jamais supprimée.** `/versions` ne renvoie que les anciennes versions, mais on ne s'y fie que si la liste correspond exactement au scan : même nombre que `version.number` et même taille cumulée que `total_size - size` (colonnes `scan_versions` / `scan_versions_size`, ajustées seulement par nos suppressions réussies), avec un fichier courant non vide. Sinon (scan absent, périmé ou incohérent), la plus récente de la liste est protégée (`rules::current_version_id`).
2. **Les versions `keep_forever` ne sont jamais supprimées.** Si le champ manque dans la réponse, la version est considérée comme protégée. Un DELETE ne repose jamais sur une liste `/versions` de plus de `PLAN_MAX_AGE_SECS` (5 min) : l'aperçu (`cleaner::prepare`) lit toujours l'API, jamais le cache, et `execute` relit la liste d'un fichier (une fois, un seul essai) quand celle du plan est plus ancienne. Une version qui n'y est plus supprimable (`rules::deletable_ids`), ou dont la liste est illisible, est écartée sans DELETE (`ExecSummary.skipped`). La même relecture couvre l'invariant 1.
3. **Toute suppression passe par un aperçu**, puis par une confirmation où l'utilisateur tape `oui` (`Overlay::Preview` puis `Overlay::Confirm`). Aucun chemin de code ne doit appeler `cleaner::execute` sans un `Plan` validé.
4. Les suppressions se font **version par version** (`DELETE /2/drive/{d}/files/{f}/versions/{v}`). L'endpoint de suppression en masse n'est pas utilisé.
5. **Un `DELETE` n'est pas rejoué** après un timeout ou une erreur 5xx, car le serveur a pu l'appliquer. Il n'est réessayé qu'après une erreur de connexion ou un 429.
6. Chaque suppression, réussie ou en échec, est **inscrite au journal** (table `deletions`), et l'est **avant son DELETE** : `Db::log_intent` écrit une ligne d'intention (`pending = 1`, issue inconnue), `Db::log_outcome` la complète au retour de la requête. Si l'intention ne peut pas être écrite, le DELETE ne part pas et le lot s'arrête ; si l'issue ne peut pas l'être, le lot s'arrête aussi. Une ligne restée en attente (arrêt de kdvc pendant la requête) est signalée à l'ouverture du drive (`Db::close_pending`, qui oublie aussi le cache des versions et la référence du scan du fichier) et reste affichée « inconnu » : ni succès, ni échec. Il en va de même quand la réponse s'est perdue (timeout, 5xx) et que la relecture ne tranche pas : `ExecSummary.unknown`, compris dans `failed`. Pendant les suppressions, un second Ctrl+C attend que la requête en cours soit journalisée avant de quitter.
7. Une règle dont le paramètre est vide ou invalide est refusée. Elle ne retombe jamais sur la valeur la plus destructrice.

Toute modification de `rules.rs`, `cleaner.rs` ou des appels DELETE doit être accompagnée de tests.

## API Infomaniak : à savoir

- Référence : https://developer.infomaniak.com/docs/api. La spec OpenAPI est à https://developer.infomaniak.com/openapi.json : interrogez-la avec `jq` plutôt que la page HTML.
- **Limite de 60 requêtes/min.** Le `RateLimiter` partagé espace les requêtes d'1 s. Un 429 repousse le limiter pour toutes les tâches, y compris les requêtes dont le créneau était déjà réservé, et l'attente `Retry-After` est plafonnée à 120 s.
- `GET /2/drive` exige `account_id` (sinon 422 `validation_failed`). On liste donc les comptes (`/1/accounts`, scope `accounts`), ou on prend ceux passés par `--account`.
- `depth=unlimited` est **refusé sur la racine** (id 1). Le scan liste donc la racine, puis les dossiers de premier niveau en profondeur, `SCAN_CONCURRENCY` (4) à la fois. Le serveur peut mettre plusieurs secondes à répondre pour chaque page, et le rate limiter partagé garantit qu'on reste sous la limite.
- Il existe deux paginations :
  - par **curseur** (`cursor` / `has_more`, sur les listings v3) ;
  - par **page** (`page` / `pages`).

  Un `has_more` sans curseur, ou un curseur déjà vu, déclenche une erreur. Il ne faut jamais tronquer une liste en silence, ni boucler.
- Champ `version` d'un fichier (avec `with=version`) : `number`, `total_size` et `keep_forever`. `number` compte les **anciennes** versions seulement (un fichier modifié une fois a `number = 1`), et l'espace des anciennes versions vaut `total_size - size`. `nb_versions` dans le cache suit la même convention.

## Cache SQLite

- `replace_tree` remplace l'arborescence d'un drive après un scan, en **une seule transaction** (arbre, agrégats, avertissement). Le contenu des dossiers dont le scan a échoué (`FailedDir`) est conservé : on descend l'ancien arbre par `parent_id` sans entrer dans ce que le scan vient de relire (un élément déplacé ne revient pas), et on lui donne le **chemin actuel du dossier** (il a pu être renommé). L'avertissement, stocké dans `drives.scan_warning`, précise pour chaque dossier si un contenu a réellement été conservé.
- Les agrégats des dossiers (`size`, `versions_size`, `versioned_files`) sont recalculés par `recompute_aggregates`. `sync_version_count` les propage aussi aux dossiers parents.
- Les versions en cache expirent au bout d'1 h (`VERSIONS_TTL_SECS`). Ce cache ne sert qu'à l'affichage (fenêtre des versions) : un aperçu de nettoyage ne le lit jamais (invariant 2).
- Les filtres de chemin utilisent une comparaison de préfixe exacte (`substr(path, 1, length(?)) = ?`), et **jamais `LIKE`**, qui ignore la casse.
- Toute transaction qui lit puis écrit passe par `Db::write_tx` (`BEGIN IMMEDIATE`). En WAL, une transaction différée échoue aussitôt (SQLITE_BUSY_SNAPSHOT, sans `busy_timeout`) si une autre tâche a écrit entre sa lecture et son écriture.
- Les requêtes récursives sur l'arbre partent de l'ensemble courant (`CROSS JOIN files`) pour utiliser l'index `parent_id` ; sinon SQLite peut parcourir `files` à chaque étape.
- Les migrations de schéma se font dans `Db::init` : `CREATE TABLE IF NOT EXISTS`, plus des `ALTER TABLE` gardés par `pragma_table_info`.
- Le **journal** (`deletions`) n'est pas dans le cache : il vit dans `journal.db`, dans le répertoire de données, attaché à chaque connexion sous le nom `journal` (`ATTACH`, toujours écrire `journal.deletions`). Effacer le cache ne doit jamais perdre une ligne du journal. `Db::move_journal` y déplace le journal des versions antérieures à la 0.2.0.

## Tests

- **Unitaires** : écrits directement dans les fichiers (`#[cfg(test)]`) de `rules.rs`, `db.rs` (SQLite en mémoire via `Db::open_in_memory`), `app.rs` et `ui.rs`.
- **Intégration** (`tests/`), tous contre une API simulée par `wiremock`. Le module `tests/common/mod.rs` fournit le jeu de données, les mocks et `client()`, sans limite de débit.
  - `api.rs` : client HTTP (pagination, 429, erreurs, DELETE non rejoué).
  - `cleaner.rs` : aperçu et exécution d'un nettoyage, journal (intention avant le DELETE, arrêt en vol, journal en panne simulé par un trigger SQLite), plan trop ancien relu, annulation, cache des versions.
  - `scanner.rs` : scan complet, scan partiel, échecs.
  - `app.rs` : parcours clavier complet de la TUI, vérifié sur le rendu d'un `TestBackend` ratatui.
- **Couverture** : `cargo llvm-cov --all-targets --summary-only`. Seuls `main.rs` et `config.rs` (terminal réel, fichiers utilisateur) ne sont pas couverts.

## CI/CD (`.github/workflows/`)

- `ci.yml` : fmt, clippy, tests Linux/macOS/Windows, MSRV, build.
- `quality.yml` : cargo-deny, couverture via cargo-llvm-cov, envoyée à Codecov et à SonarQube Cloud (secrets `CODECOV_TOKEN` et `SONAR_TOKEN`).
- `codeql.yml`, `scorecard.yml` : analyses de sécurité.
- `verify-lockfile.yml` : `gh actions-lock --verify`. Les actions sont épinglées par SHA en ligne **et** verrouillées dans `.github/workflows/actions.lock` (`github/gh-actions-lock`). Après tout ajout ou changement de `uses:`, lancer `gh actions-lock --no-narrow` (sans `--no-narrow`, l'outil réécrit les SHA en tags) ; ne jamais éditer ni supprimer le verrou à la main, Renovate le régénère. `dtolnay/rust-toolchain` est épinglée sur un commit de `master` avec l'entrée `toolchain` : ses branches `stable` et `1.xx` sont réécrites (force-push) en amont, ce qui invalide le verrou.
- `release.yml` : se déclenche sur un tag `vX.Y.Z`, qui doit être égal à `version` dans `Cargo.toml`. Il produit les binaires de 6 cibles, avec SHA-256 et attestation de provenance.
- Dépendances : **Renovate** (`renovate.json`). Dependabot n'est pas utilisé pour les mises à jour.

## Site (`site/`)

Site de présentation (Eleventy, https://kdvc.sylvain.dev), indépendant du binaire : voir `site/README.md`. Vérifier avec `npm test` dans `site/`. Les liens de téléchargement suivent `version` dans `Cargo.toml` et les noms d'archives de `release.yml` ; un changement d'écran de la TUI demande de relancer `site/captures/capturer.sh`. `site/captures/serveur.py` est un faux serveur kDrive, utilisable aussi pour essayer la TUI à la main (`KDVC_API_URL`).

## Conventions

- Suivez le style existant : modules courts, `anyhow::Result`, erreurs contextualisées (`with_context`), pas d'`unwrap()` hors tests.
- Toute opération longue doit afficher un indicateur animé (`ui::spinner`) et être couverte par `App::loading()`, qui accélère le redessin.
- Une erreur dans un gestionnaire de touche ou d'événement s'affiche dans la barre d'état (`app.status`). Elle ne doit pas fermer la TUI.
- Commits en français, au présent, avec un titre court et une liste à puces si nécessaire.
