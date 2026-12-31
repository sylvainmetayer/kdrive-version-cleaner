use crate::db::DbPaths;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Result, bail};
use reqwest::StatusCode;
use tokio::sync::mpsc::UnboundedSender;

use crate::api::{Client, HttpError};
use crate::db::{Db, Entry, LogEntry};
use crate::events::AppEvent;
use crate::now;
use crate::rules::{self, Rule};

#[derive(Debug, Clone)]
pub struct PlannedDeletion {
    pub file_id: i64,
    pub path: String,
    pub version_id: i64,
    pub created_at: i64,
    pub size: i64,
    /// Date de la lecture de `/versions` qui a placé cette version dans le plan.
    pub listed_at: i64,
}

#[derive(Debug, Clone, Default)]
pub struct Plan {
    pub rule: String,
    pub items: Vec<PlannedDeletion>,
    pub files_checked: usize,
    /// Fichiers ayant au moins une version à supprimer.
    pub files_affected: usize,
    pub total_size: i64,
    /// Fichiers dont les versions n'ont pas pu être chargées.
    pub errors: Vec<String>,
    pub cancelled: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ExecSummary {
    pub deleted: usize,
    pub failed: usize,
    /// Échecs dont on ignore l'effet : le serveur a pu supprimer la version.
    pub unknown: usize,
    /// Versions du plan écartées à l'exécution, sans DELETE : la liste relue ne
    /// permettait plus de les supprimer (ou n'a pas pu être relue).
    pub skipped: usize,
    pub freed: i64,
    pub cancelled: bool,
    /// Raison de l'arrêt anticipé du lot (token refusé, échecs en série).
    pub stopped: Option<String>,
    pub errors: Vec<String>,
}

pub type Cancel = Arc<AtomicBool>;

/// Au-delà, une liste de versions en cache est rechargée depuis l'API.
const VERSIONS_TTL_SECS: i64 = 3600;

/// Âge maximal de la liste `/versions` sur laquelle repose un DELETE. Au-delà,
/// `execute` relit la liste du fichier avant d'y supprimer quoi que ce soit : une
/// version marquée « conserver » ou devenue courante depuis l'aperçu est écartée.
///
/// Un lot confirmé aussitôt ne coûte donc aucune requête de plus. Un gros lot (ou
/// un aperçu laissé ouvert) coûte au plus une lecture par fichier, soit une
/// requête de plus par fichier sous la limite de 60 requêtes/min.
pub const PLAN_MAX_AGE_SECS: i64 = 300;

/// Au-delà de ce nombre de fichiers en échec d'affilée, le reste du lot n'est pas tenté.
const MAX_CONSECUTIVE_FAILED_FILES: usize = 5;

/// Versions d'un fichier, depuis le cache (si récent) ou l'API.
pub async fn load_versions(
    client: &Client,
    db: &mut Db,
    drive_id: i64,
    file_id: i64,
) -> Result<Vec<crate::api::Version>> {
    let now = now();
    if let Some(v) = db.cached_versions(drive_id, file_id, now - VERSIONS_TTL_SECS)? {
        return Ok(v);
    }
    fetch_versions(client, db, drive_id, file_id).await
}

/// Versions d'un fichier lues dans l'API, sans consulter le cache (qui est mis à jour).
///
/// L'aperçu d'un nettoyage passe par ici : une version marquée « conserver » dans
/// kDrive après un premier chargement ne doit pas entrer dans le plan.
pub async fn fetch_versions(
    client: &Client,
    db: &mut Db,
    drive_id: i64,
    file_id: i64,
) -> Result<Vec<crate::api::Version>> {
    let versions = client.list_versions(drive_id, file_id).await?;
    db.save_versions(drive_id, file_id, &versions, now())?;
    db.sync_version_count(drive_id, file_id, &versions)?;
    Ok(versions)
}

/// Charge les versions des fichiers ciblés et calcule ce que la règle supprimerait.
/// Ne supprime rien.
pub async fn prepare(
    client: Client,
    db_path: DbPaths,
    drive_id: i64,
    targets: Vec<Entry>,
    rule: Rule,
    tx: UnboundedSender<AppEvent>,
    cancel: Cancel,
) {
    let result = async {
        let mut db = Db::open(&db_path)?;
        let mut plan = Plan {
            rule: rule.label(),
            ..Default::default()
        };
        let targets: Vec<Entry> = targets
            .into_iter()
            // Pas de filtre sur nb_versions : le compte du scan peut être périmé.
            .filter(|e| !e.is_dir)
            .collect();
        let total = targets.len();
        let now = now();
        for (i, entry) in targets.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                plan.cancelled = true;
                break;
            }
            let _ = tx.send(AppEvent::PrepareProgress { done: i, total });
            let listed_at = crate::now();
            let versions = match fetch_versions(&client, &mut db, drive_id, entry.id).await {
                Ok(v) => v,
                // Token refusé : les fichiers suivants le seraient aussi, un par seconde.
                Err(e) if is_unauthorized(&e) => return Err(e),
                Err(e) => {
                    plan.errors.push(format!("{} : {e:#}", entry.path));
                    continue;
                }
            };
            plan.files_checked += 1;
            // Référence du scan relue dans le cache, qu'une suppression a pu ajuster.
            // Illisible : aucune référence, la plus récente reste protégée.
            let scan = db
                .entry(drive_id, entry.id)
                .ok()
                .flatten()
                .and_then(|e| e.scan());
            let selected = rules::select_versions(&versions, scan, &rule, now);
            if !selected.is_empty() {
                plan.files_affected += 1;
            }
            for v in selected {
                plan.total_size += v.size;
                plan.items.push(PlannedDeletion {
                    file_id: entry.id,
                    path: entry.path.clone(),
                    version_id: v.id,
                    created_at: v.created_at,
                    size: v.size,
                    listed_at,
                });
            }
        }
        let _ = tx.send(AppEvent::PrepareProgress { done: total, total });
        anyhow::Ok(plan)
    }
    .await;
    let _ = tx.send(AppEvent::PrepareDone(result.map_err(|e| format!("{e:#}"))));
}

/// Vrai si le serveur a pu appliquer la requête malgré l'erreur : timeout, erreur
/// réseau, 5xx ou réponse illisible. Un 4xx (404 compris) est une réponse nette.
fn ambiguous(e: &anyhow::Error) -> bool {
    match e.downcast_ref::<HttpError>() {
        Some(h) => !h.status.is_client_error(),
        None => e.downcast_ref::<reqwest::Error>().is_some(),
    }
}

/// Token expiré ou révoqué : les suppressions suivantes échoueraient aussi.
fn is_unauthorized(e: &anyhow::Error) -> bool {
    e.downcast_ref::<HttpError>()
        .is_some_and(|h| h.status == StatusCode::UNAUTHORIZED)
}

/// Après un DELETE à l'issue inconnue : la version a-t-elle disparu de la liste ?
///
/// Une version présente (par son id) est un échec. Son absence ne prouve la
/// suppression que si la liste correspond exactement au scan moins cette version,
/// comme pour l'invariant de la version courante, et n'est pas vide : une liste
/// vide peut aussi venir d'un fichier mis à la corbeille ou disparu. Sinon,
/// l'issue reste inconnue (erreur). Un seul essai : un lot en panne ne s'allonge pas.
async fn deleted_on_server(
    client: &Client,
    drive_id: i64,
    item: &PlannedDeletion,
    scan: Option<rules::ScanVersions>,
) -> Result<bool> {
    let versions = client.check_versions(drive_id, item.file_id).await?;
    if versions.iter().any(|v| v.id == item.version_id) {
        return Ok(false);
    }
    if versions.is_empty() {
        bail!("version absente, mais liste vide : fichier peut-être supprimé");
    }
    let expected = scan.map(|s| rules::ScanVersions {
        count: s.count - 1,
        size: s.size - item.size,
        ..s
    });
    if !rules::matches_scan(&versions, expected) {
        bail!("version absente, mais liste incohérente avec le scan");
    }
    Ok(true)
}

/// Dernière relecture de la liste d'un fichier pendant l'exécution.
struct Recheck {
    at: i64,
    /// Versions encore supprimables, ou l'erreur de la relecture.
    deletable: Result<HashSet<i64>, String>,
}

/// Ce qu'une tentative impose à la suite du lot.
#[derive(Default)]
struct Flags {
    unauthorized: bool,
    /// Le journal n'a pas pu être écrit : plus aucune suppression ne doit partir.
    journal_down: bool,
}

struct Run {
    client: Client,
    db: Db,
    drive_id: i64,
    cancel: Cancel,
    summary: ExecSummary,
    /// Fichiers en échec depuis le dernier succès : les versions d'un même fichier
    /// (corbeille, droits) ne comptent qu'une fois, contiguës ou non.
    failed_files: HashSet<i64>,
    rechecks: HashMap<i64, Recheck>,
}

impl Run {
    /// Référence du scan relue dans le cache (illisible : rien n'est prouvé).
    fn scan(&self, file_id: i64) -> Option<rules::ScanVersions> {
        self.db
            .entry(self.drive_id, file_id)
            .ok()
            .flatten()
            .and_then(|e| e.scan())
    }

    /// Invariants 1 et 2 à l'exécution : si la liste dont vient `item` a plus de
    /// `PLAN_MAX_AGE_SECS`, elle est relue (un seul essai, une fois par fichier et
    /// par période) et la version n'est supprimée que si elle y est encore
    /// supprimable. `Err` : raison pour laquelle la version est écartée.
    async fn still_deletable(&mut self, item: &PlannedDeletion, flags: &mut Flags) -> Result<()> {
        let known = self
            .rechecks
            .get(&item.file_id)
            .map_or(item.listed_at, |r| r.at);
        if now() - known > PLAN_MAX_AGE_SECS {
            let at = now();
            let read = self
                .client
                .check_versions(self.drive_id, item.file_id)
                .await;
            let deletable = match read {
                Ok(versions) => {
                    let ids = rules::deletable_ids(&versions, self.scan(item.file_id));
                    // Le cache suit la liste relue (au mieux : il n'est qu'un affichage).
                    let _ = self
                        .db
                        .save_versions(self.drive_id, item.file_id, &versions, at);
                    let _ = self
                        .db
                        .sync_version_count(self.drive_id, item.file_id, &versions);
                    Ok(ids)
                }
                Err(e) => {
                    flags.unauthorized = is_unauthorized(&e);
                    Err(format!("{e:#}"))
                }
            };
            self.rechecks
                .insert(item.file_id, Recheck { at, deletable });
        }
        match self.rechecks.get(&item.file_id).map(|r| &r.deletable) {
            // Liste assez récente pour ne pas être relue.
            None => Ok(()),
            Some(Ok(ids)) if ids.contains(&item.version_id) => Ok(()),
            Some(Ok(_)) => bail!(
                "elle n'est plus supprimable (marquée « conserver », devenue la plus \
                 récente ou disparue depuis l'aperçu)"
            ),
            Some(Err(e)) => {
                // Comme un DELETE refusé : un fichier en échec de plus.
                self.failed_files.insert(item.file_id);
                bail!("liste des versions illisible avant la suppression : {e}")
            }
        }
    }

    /// Envoie le DELETE de `item`, dont l'intention est déjà au journal (ligne `row`),
    /// puis inscrit l'issue et met le cache à jour.
    async fn delete(&mut self, item: &PlannedDeletion, row: i64) -> Flags {
        let (client, drive_id) = (self.client.clone(), self.drive_id);
        let mut flags = Flags::default();
        let mut res = client
            .delete_version(drive_id, item.file_id, item.version_id)
            .await;
        let mut error = res.as_ref().err().map(|e| format!("{e:#}"));
        let mut unknown = false;
        // Un 403 peut ne viser qu'un fichier : c'est un échec ordinaire, compté par fichier.
        flags.unauthorized = res.as_ref().err().is_some_and(is_unauthorized);
        // Issue inconnue : on relit la liste des versions, sans jamais rejouer le DELETE.
        // Annulation demandée : pas de relecture, l'issue reste inconnue au journal.
        if let Err(e) = &res
            && ambiguous(e)
            && self.cancel.load(Ordering::Relaxed)
        {
            unknown = true;
            error = Some(format!("issue inconnue, relecture annulée : {e:#}"));
        } else if let Err(e) = &res
            && ambiguous(e)
        {
            // Référence du scan lue avant la relecture.
            let scan = self.scan(item.file_id);
            let (deleted, verdict) = match deleted_on_server(&client, drive_id, item, scan).await {
                Ok(true) => (
                    true,
                    "suppression confirmée par relecture des versions".into(),
                ),
                Ok(false) => (false, "version toujours présente à la relecture".into()),
                Err(v) => {
                    flags.unauthorized |= is_unauthorized(&v);
                    unknown = true;
                    (
                        false,
                        format!("issue inconnue, relecture impossible : {v:#}"),
                    )
                }
            };
            // L'issue inconnue d'abord : la colonne du journal coupe la fin.
            error = Some(if unknown {
                format!("{verdict} ; {e:#}")
            } else {
                format!("{e:#} ; {verdict}")
            });
            if deleted {
                res = Ok(());
            }
        }
        // En cas d'échec d'écriture, la ligne d'intention reste au journal, avec
        // une issue inconnue : la requête n'est pas sans trace.
        if let Err(e) = self.db.log_outcome(
            row,
            now(),
            (!unknown).then_some(res.is_ok()),
            error.as_deref(),
        ) {
            self.summary.errors.push(format!("journal : {e:#}"));
            flags.journal_down = true;
        }
        let summary = &mut self.summary;
        match error.filter(|_| res.is_err()) {
            None => {
                self.failed_files.clear();
                summary.deleted += 1;
                summary.freed += item.size;
                if let Err(e) =
                    self.db
                        .remove_version(drive_id, item.file_id, item.version_id, item.size)
                {
                    summary.errors.push(format!("cache : {e:#}"));
                }
            }
            Some(e) => {
                self.failed_files.insert(item.file_id);
                summary.failed += 1;
                summary.unknown += usize::from(unknown);
                // L'état réel de la version est inconnu (déjà supprimée lors d'un essai
                // précédent, modifiée entre-temps…) : on recharge la liste au prochain usage.
                if let Err(e) = self.db.forget_versions(drive_id, item.file_id) {
                    summary.errors.push(format!("cache : {e:#}"));
                }
                summary
                    .errors
                    .push(format!("{} (version {}) : {e}", item.path, item.version_id));
            }
        }
        flags
    }
}

/// Supprime les versions d'un plan validé. Chaque suppression est inscrite au
/// journal **avant** son DELETE (intention), puis complétée par son issue : une
/// requête interrompue (terminal fermé, signal, panique) laisse une ligne « issue
/// inconnue ». Sans journal, aucun DELETE ne part.
pub async fn execute(
    client: Client,
    db_path: DbPaths,
    drive_id: i64,
    plan: Plan,
    tx: UnboundedSender<AppEvent>,
    cancel: Cancel,
) {
    let db = match Db::open(&db_path) {
        Ok(db) => db,
        Err(e) => {
            let summary = ExecSummary {
                errors: vec![format!("{e:#}")],
                ..Default::default()
            };
            let _ = tx.send(AppEvent::ExecDone(summary));
            return;
        }
    };
    let mut run = Run {
        client,
        db,
        drive_id,
        cancel,
        summary: ExecSummary::default(),
        failed_files: HashSet::new(),
        rechecks: HashMap::new(),
    };
    let total = plan.items.len();
    for (i, item) in plan.items.iter().enumerate() {
        if run.cancel.load(Ordering::Relaxed) {
            run.summary.cancelled = true;
            break;
        }
        let left = total - i - 1;
        let mut flags = Flags::default();
        if let Err(why) = run.still_deletable(item, &mut flags).await {
            run.summary.skipped += 1;
            run.summary.errors.push(format!(
                "{} (version {}) : non supprimée, {why:#}",
                item.path, item.version_id
            ));
        } else {
            let intent = run.db.log_intent(&LogEntry {
                ts: now(),
                drive_id,
                file_id: item.file_id,
                path: item.path.clone(),
                version_id: item.version_id,
                version_created_at: item.created_at,
                size: item.size,
                ok: false,
                error: None,
                pending: true,
            });
            match intent {
                Ok(row) => flags = run.delete(item, row).await,
                Err(e) => {
                    run.summary.errors.push(format!("journal : {e:#}"));
                    run.summary.stopped = Some(format!(
                        "Lot arrêté : journal des suppressions inaccessible, requête non \
                         envoyée. {} version(s) non tentée(s).",
                        left + 1
                    ));
                    break;
                }
            }
        }
        let s = &run.summary;
        let _ = tx.send(AppEvent::ExecProgress {
            done: s.deleted + s.failed + s.skipped,
            total,
            freed: s.freed,
            failed: s.failed,
        });
        let reason = if flags.journal_down {
            "journal des suppressions inaccessible".to_string()
        } else if flags.unauthorized {
            "token refusé par l'API (HTTP 401)".to_string()
        } else if run.failed_files.len() >= MAX_CONSECUTIVE_FAILED_FILES {
            format!("{} fichiers consécutifs en échec", run.failed_files.len())
        } else {
            continue;
        };
        if left > 0 {
            run.summary.stopped = Some(format!(
                "Lot arrêté : {reason}. {left} version(s) non tentée(s)."
            ));
            break;
        }
    }
    if let Err(e) = run.db.recompute_aggregates(drive_id) {
        run.summary.errors.push(format!("cache : {e:#}"));
    }
    let _ = tx.send(AppEvent::ExecDone(run.summary));
}
