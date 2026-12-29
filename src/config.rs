use std::path::PathBuf;

use crate::db::DbPaths;

use anyhow::{Context, Result, bail};
use directories::ProjectDirs;

pub const TOKEN_ENV: &str = "KDRIVE_TOKEN";

fn dirs() -> Result<ProjectDirs> {
    ProjectDirs::from("", "", "kdvc").context("impossible de déterminer le dossier utilisateur")
}

pub fn token_path() -> Result<PathBuf> {
    Ok(dirs()?.config_dir().join("token"))
}

/// Cache dans le répertoire de cache, journal dans celui des données : vider
/// `~/.cache` ne doit pas effacer la trace des suppressions.
pub fn db_paths() -> Result<DbPaths> {
    let dirs = dirs()?;
    for dir in [dirs.cache_dir(), dirs.data_dir()] {
        std::fs::create_dir_all(dir).with_context(|| format!("création de {}", dir.display()))?;
        // Les deux bases listent tous les fichiers du drive. Au mieux : un refus n'empêche rien.
        #[cfg(unix)]
        let _ = std::fs::set_permissions(dir, std::os::unix::fs::PermissionsExt::from_mode(0o700));
    }
    Ok(DbPaths {
        cache: dirs.cache_dir().join("cache.db"),
        journal: dirs.data_dir().join("journal.db"),
    })
}

/// Lit le token depuis `KDRIVE_TOKEN`, sinon depuis `~/.config/kdvc/token`.
pub fn load_token() -> Result<String> {
    if let Ok(t) = std::env::var(TOKEN_ENV)
        && !t.trim().is_empty()
    {
        return Ok(t.trim().to_string());
    }
    let path = token_path()?;
    match std::fs::read_to_string(&path) {
        Ok(t) if !t.trim().is_empty() => {
            warn_if_world_readable(&path);
            Ok(t.trim().to_string())
        }
        // Fichier présent mais illisible (droits, contenu non UTF-8…) : on le dit.
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("lecture du token {} impossible", path.display()))
        }
        _ => bail!(
            "aucun token API trouvé.\n\
             Créez un token (scope « drive ») sur https://manager.infomaniak.com/v3/ng/profile/user/token/list\n\
             puis exportez-le dans {TOKEN_ENV} ou enregistrez-le dans {} (chmod 600).",
            path.display()
        ),
    }
}

#[cfg(unix)]
fn warn_if_world_readable(path: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(meta) = std::fs::metadata(path)
        && meta.permissions().mode() & 0o077 != 0
    {
        eprintln!(
            "attention : {} est lisible par d'autres utilisateurs (chmod 600 conseillé)",
            path.display()
        );
    }
}

#[cfg(not(unix))]
fn warn_if_world_readable(_: &std::path::Path) {}
