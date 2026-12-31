//! Parcours clavier de la TUI et rendu des écrans, contre une API simulée.
mod common;

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use common::*;
use kdvc::api::Drive;
use kdvc::app::{App, Overlay, Tab};
use kdvc::cleaner::{Plan, PlannedDeletion};
use kdvc::db::FailedDir;
use kdvc::events::AppEvent;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use wiremock::MockServer;

struct Harness {
    app: App,
    rx: UnboundedReceiver<AppEvent>,
    term: Terminal<TestBackend>,
    _dir: tempfile::TempDir,
}

impl Harness {
    fn new(server: &MockServer, drives: usize) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let db_path = DbPaths::in_dir(dir.path());
        let db = seed(&db_path);
        let mut list = vec![Drive {
            id: DRIVE,
            name: "Mon kDrive".into(),
            size: None,
            used_size: None,
        }];
        if drives > 1 {
            list.push(Drive {
                id: 8,
                name: "Autre".into(),
                size: None,
                used_size: None,
            });
        }
        let (tx, rx) = unbounded_channel();
        let app = App::new(client(server), db, db_path, tx, list);
        Self {
            app,
            rx,
            term: Terminal::new(TestBackend::new(140, 40)).unwrap(),
            _dir: dir,
        }
    }

    fn key(&mut self, code: KeyCode) {
        self.key_mod(code, KeyModifiers::NONE);
    }

    fn key_mod(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        self.app
            .on_terminal_event(Event::Key(KeyEvent::new(code, modifiers)))
            .unwrap();
    }

    fn type_str(&mut self, s: &str) {
        for c in s.chars() {
            self.key(KeyCode::Char(c));
        }
    }

    fn screen(&mut self) -> String {
        self.term
            .draw(|f| kdvc::ui::draw(f, &mut self.app))
            .unwrap();
        let buf = self.term.backend().buffer();
        let mut out = String::new();
        for y in 0..buf.area.height {
            for x in 0..buf.area.width {
                out.push_str(buf[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    /// Transmet les événements des tâches de fond jusqu'à `done`.
    async fn pump(&mut self, done: impl Fn(&AppEvent) -> bool) {
        loop {
            let ev = tokio::time::timeout(std::time::Duration::from_secs(5), self.rx.recv())
                .await
                .expect("délai dépassé")
                .expect("canal fermé");
            let stop = done(&ev);
            self.app.on_app_event(ev).unwrap();
            if stop {
                return;
            }
        }
    }
}

#[tokio::test]
async fn tabs_and_explorer_navigation() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();
    assert!(h.app.scan.is_none(), "cache récent : pas de scan");

    let s = h.screen();
    assert!(
        s.contains("Statistiques") && s.contains("Mon kDrive"),
        "{s}"
    );

    h.key(KeyCode::Char('2'));
    assert_eq!(h.app.tab, Tab::Explorer);
    h.key(KeyCode::Enter); // Docs/ (dossiers en premier)
    assert_eq!(h.app.cwd.path, "/Docs");
    let s = h.screen();
    assert!(s.contains("budget.xlsx") && s.contains("a.txt"), "{s}");
    h.key(KeyCode::Left);
    assert_eq!(h.app.cwd.path, "/");

    for (k, tab) in [
        ('3', Tab::Top),
        ('4', Tab::Search),
        ('5', Tab::Log),
        ('1', Tab::Stats),
    ] {
        h.key(KeyCode::Char(k));
        assert_eq!(h.app.tab, tab);
        h.screen();
    }
    h.key(KeyCode::Tab);
    assert_eq!(h.app.tab, Tab::Explorer);
    h.key(KeyCode::BackTab);
    assert_eq!(h.app.tab, Tab::Stats);

    h.key(KeyCode::Char('?'));
    assert!(h.screen().contains("Aide"));
    h.key(KeyCode::Esc);
    assert!(matches!(h.app.overlay, Overlay::None));

    h.key(KeyCode::Char('q'));
    assert!(h.app.quit);
}

#[tokio::test]
async fn double_ctrl_c_waits_for_inflight_delete() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();
    h.app.overlay = Overlay::Executing {
        done: 0,
        total: 3,
        freed: 0,
        failed: 0,
    };
    h.app.cancel = Some(Arc::new(AtomicBool::new(false)));
    h.key_mod(KeyCode::Char('c'), KeyModifiers::CONTROL);
    h.key_mod(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(
        !h.app.quit,
        "un DELETE en vol doit être journalisé avant de quitter"
    );
    assert!(h.app.status.contains("Fermeture"), "{}", h.app.status);
    h.app
        .on_app_event(AppEvent::ExecDone(Default::default()))
        .unwrap();
    assert!(h.app.quit);
}

#[tokio::test]
async fn manual_deletion_full_flow() {
    let server = MockServer::start().await;
    mock_versions(&server, 20, budget_versions()).await;
    mock_delete(&server, 20, 4, 200).await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();

    // Top fichiers → budget.xlsx (plus gros poids de versions) → versions.
    h.key(KeyCode::Char('3'));
    h.key(KeyCode::Enter);
    h.pump(|e| matches!(e, AppEvent::Versions { .. })).await;
    let s = h.screen();
    assert!(s.contains("protégée (plus récente)"), "{s}");

    // La plus récente est protégée : Espace ne la coche pas.
    h.key(KeyCode::Char(' '));
    let Overlay::Versions(view) = &h.app.overlay else {
        panic!()
    };
    assert!(view.marked.is_empty());
    h.key(KeyCode::Down);
    h.key(KeyCode::Char(' ')); // coche la version 4
    let Overlay::Versions(view) = &h.app.overlay else {
        panic!()
    };
    assert_eq!(view.marked.iter().copied().collect::<Vec<_>>(), vec![4]);

    h.key(KeyCode::Char('c'));
    assert!(matches!(h.app.overlay, Overlay::Preparing { .. }));
    h.screen();
    h.pump(|e| matches!(e, AppEvent::PrepareDone(_))).await;
    let s = h.screen();
    assert!(
        s.contains("Aperçu") && s.contains("1 version(s) à supprimer"),
        "{s}"
    );

    // Confirmation : « non » ne déclenche rien, Échap revient à l'aperçu.
    h.key(KeyCode::Enter);
    h.type_str("non");
    h.key(KeyCode::Enter);
    assert!(matches!(h.app.overlay, Overlay::Confirm { .. }));
    assert!(h.screen().contains("Tapez « oui »"));
    h.key(KeyCode::Esc);
    assert!(matches!(h.app.overlay, Overlay::Preview { .. }));

    h.key(KeyCode::Enter);
    h.type_str("oui");
    h.key(KeyCode::Enter);
    assert!(matches!(h.app.overlay, Overlay::Executing { .. }));
    h.screen();
    h.pump(|e| matches!(e, AppEvent::ExecDone(_))).await;
    let s = h.screen();
    assert!(s.contains("1 version(s) supprimée(s)"), "{s}");
    h.key(KeyCode::Enter);

    h.key(KeyCode::Char('5'));
    let s = h.screen();
    assert!(s.contains("Journal — 1 suppression(s)"), "{s}");
    server.verify().await;
}

#[tokio::test]
async fn old_scan_blocks_group_cleanup() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();
    h.app.drive.as_mut().unwrap().scanned_at = Some(kdvc::now() - 2 * 86_400);

    // Un dossier, puis tout le contenu : refusés, le scan ne dit plus ce qu'ils contiennent.
    h.key(KeyCode::Char('2'));
    for key in ['c', 'C'] {
        h.app.status.clear();
        h.key(KeyCode::Char(key));
        assert!(matches!(h.app.overlay, Overlay::None), "{key}");
        assert!(h.app.status.contains("rescanner"), "{key}");
    }
    // Un fichier choisi seul reste permis : l'aperçu relit ses versions dans kDrive.
    h.key(KeyCode::Enter);
    h.key(KeyCode::Char('c'));
    assert!(matches!(h.app.overlay, Overlay::RulePicker(_)));
}

#[tokio::test]
async fn rule_picker_and_search() {
    let server = MockServer::start().await;
    mock_versions(&server, 20, budget_versions()).await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();

    // Recherche « bud » puis nettoyage de tous les résultats.
    h.key(KeyCode::Char('4'));
    h.key(KeyCode::Char('/'));
    h.type_str("bud");
    h.key(KeyCode::Tab);
    h.key(KeyCode::BackTab);
    h.key(KeyCode::Enter);
    assert_eq!(h.app.search_results.len(), 1);
    assert!(h.screen().contains("Résultats (1)"));

    h.key(KeyCode::Char('C'));
    assert!(h.screen().contains("Règle de nettoyage"));
    // Paramètre vidé : Entrée est refusé.
    h.key(KeyCode::Backspace);
    h.key(KeyCode::Enter);
    assert!(h.app.status.contains("Paramètre invalide"));
    assert!(matches!(h.app.overlay, Overlay::RulePicker(_)));
    // « plus de 150 jours » : supprime 1 (300 j), protège 2 (keep_forever).
    h.key(KeyCode::Down);
    h.type_str("150");
    h.key(KeyCode::Enter);
    h.pump(|e| matches!(e, AppEvent::PrepareDone(_))).await;
    let Overlay::Preview { plan, .. } = &h.app.overlay else {
        panic!()
    };
    assert_eq!(
        plan.items.iter().map(|i| i.version_id).collect::<Vec<_>>(),
        vec![1]
    );
    h.key(KeyCode::Esc);
    assert!(matches!(h.app.overlay, Overlay::None));

    // Fichier sans ancienne version dans une liste : rien à nettoyer.
    h.key(KeyCode::Char('/'));
    for _ in 0..3 {
        h.key(KeyCode::Backspace);
    }
    h.type_str("zzz");
    h.key(KeyCode::Enter);
    h.key(KeyCode::Char('C'));
    assert!(h.app.status.contains("Aucune ancienne version"));
}

#[tokio::test]
async fn drive_picker_and_scan_events() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 2);
    h.app.open_drive_picker();
    assert!(h.screen().contains("Choisir un drive"));
    h.key(KeyCode::Enter);
    assert_eq!(h.app.drive_id(), Some(DRIVE));

    // Progression puis fin d'un scan partiel.
    h.app
        .on_app_event(AppEvent::ScanProgress {
            files: 1234,
            dirs_done: 1,
            dirs_total: 3,
            current: "Docs".into(),
        })
        .unwrap();
    let screen = h.screen();
    assert!(screen.contains("dossiers 1/3"), "{screen}");
    assert!(screen.contains("Docs"), "{screen}");
    assert!(h.app.loading());
    h.app
        .on_app_event(AppEvent::ScanDone(Ok(vec!["/Photos (403)".into()])))
        .unwrap();
    assert!(h.app.scan.is_none());
    assert!(!h.app.loading());
    assert!(h.app.status.contains("Scan partiel"), "{}", h.app.status);
    h.app
        .on_app_event(AppEvent::ScanDone(Err("réseau".into())))
        .unwrap();
    assert!(h.app.status.contains("Échec du scan"));

    // Ctrl+C sans opération en cours : quitte.
    h.key_mod(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(h.app.quit);
}

#[tokio::test]
async fn rescan_export_and_cancel() {
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/3/drive/{DRIVE}/files/1/files")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "result": "success", "has_more": false,
            "data": [{"id": 30, "name": "notes.md", "type": "file", "parent_id": 1, "size": 100,
                      "version": {"number": 2, "total_size": 200, "keep_forever": false}}]
        })))
        .mount(&server)
        .await;
    mock_versions(
        &server,
        30,
        json!([
            {"id": 2, "size": 100, "created_at": kdvc::now()},
            {"id": 1, "size": 100, "created_at": kdvc::now() - 10 * DAY},
        ]),
    )
    .await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();

    // r : rescan (un seul fichier à la racine).
    h.key(KeyCode::Char('r'));
    assert!(h.app.scan.is_some());
    // Pendant un scan, le nettoyage est bloqué.
    h.key(KeyCode::Char('3'));
    h.key(KeyCode::Char('c'));
    assert!(h.app.status.contains("fin du scan"), "{}", h.app.status);
    h.pump(|e| matches!(e, AppEvent::ScanDone(_))).await;
    assert!(
        h.app.status.contains("Scan terminé : 1 fichiers"),
        "{}",
        h.app.status
    );

    // Lancement d'un aperçu puis Échap : demande d'annulation.
    h.key(KeyCode::Char('c'));
    h.key(KeyCode::Down);
    h.key(KeyCode::Down);
    h.key(KeyCode::Enter);
    assert!(matches!(h.app.overlay, Overlay::Preparing { .. }));
    h.key(KeyCode::Esc);
    assert_eq!(h.app.status, "Annulation…");
    h.pump(|e| matches!(e, AppEvent::PrepareDone(_))).await;

    // Export CSV du journal (vide) dans un dossier temporaire.
    let out = tempfile::tempdir().unwrap();
    let path = h.app.export_log(out.path()).unwrap();
    let csv = std::fs::read_to_string(path).unwrap();
    assert!(csv.starts_with("date,drive_id,file_id,chemin"));
}

#[tokio::test]
async fn drive_picker_keys() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 2);
    // Sans drive choisi, Échap ne ferme pas le sélecteur, q quitte.
    h.app.open_drive_picker();
    h.key(KeyCode::Esc);
    assert!(matches!(h.app.overlay, Overlay::DrivePicker(_)));
    h.key(KeyCode::Down);
    h.key(KeyCode::Up);
    h.key(KeyCode::Enter);
    // Drive choisi : d rouvre le sélecteur, Échap le ferme.
    h.key(KeyCode::Char('d'));
    assert!(matches!(h.app.overlay, Overlay::DrivePicker(_)));
    h.key(KeyCode::Esc);
    assert!(matches!(h.app.overlay, Overlay::None));
    h.app.open_drive_picker();
    h.app.drive = None;
    h.key(KeyCode::Char('q'));
    assert!(h.app.quit);
}

#[tokio::test]
async fn interrupted_deletion_is_reported_at_startup() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    // Session précédente : intention inscrite, kdvc arrêté avant la réponse.
    h.app
        .db
        .log_intent(&kdvc::db::LogEntry {
            ts: kdvc::now(),
            drive_id: DRIVE,
            file_id: 30,
            path: "/notes.md".into(),
            version_id: 30,
            version_created_at: 0,
            size: 40,
            ok: false,
            error: None,
            pending: true,
        })
        .unwrap();

    h.app.select_drive(DRIVE, false).unwrap();
    assert!(
        h.app.status.contains("1 suppression(s) interrompue(s)"),
        "{}",
        h.app.status
    );
    h.key(KeyCode::Char('5'));
    let s = h.screen();
    assert!(s.contains("inconnu") && s.contains("/notes.md"), "{s}");
    assert!(s.contains("Journal — 0 suppression(s)"), "{s}");
    // L'export distingue l'issue inconnue d'un échec.
    let out = tempfile::tempdir().unwrap();
    let csv = std::fs::read_to_string(h.app.export_log(out.path()).unwrap()).unwrap();
    assert!(csv.contains("issue inconnue"), "{csv}");

    // Signalée une seule fois.
    h.app.status.clear();
    h.app.select_drive(DRIVE, false).unwrap();
    assert!(!h.app.status.contains("interrompue"), "{}", h.app.status);
}

#[tokio::test]
async fn cancelled_search_edit_restores_the_applied_fields() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();
    h.key(KeyCode::Char('4'));
    h.key(KeyCode::Char('/'));
    h.type_str("bud");
    h.key(KeyCode::Enter);
    h.key(KeyCode::Char('/'));
    h.type_str("zzz");
    h.key(KeyCode::Esc);
    // Le formulaire redit la recherche dont « C » nettoierait les résultats.
    assert_eq!(h.app.search.fields[0], "bud");
}

#[tokio::test]
async fn cursor_follows_its_file_when_the_list_is_resorted() {
    let server = MockServer::start().await;
    let now = kdvc::now();
    let version = |id: i64| serde_json::json!({"id": id, "size": 9000, "created_at": now - 1000 + id, "keep_forever": false});
    mock_versions(&server, 30, (6..10).map(version).collect()).await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();
    h.key(KeyCode::Char('3'));
    h.key(KeyCode::Down);
    let before = h.app.top_state.selected().unwrap();
    let id = h.app.top[before].id;
    assert_eq!(id, 30);
    // Ses versions, plus lourdes que prévu, le font remonter dans le top.
    h.key(KeyCode::Enter);
    h.pump(|e| matches!(e, AppEvent::Versions { .. })).await;
    let after = h.app.top_state.selected().unwrap();
    assert_ne!(after, before);
    assert_eq!(h.app.top[after].id, id);
}

#[tokio::test]
async fn preview_keeps_the_file_name_on_a_narrow_terminal() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();
    h.term = Terminal::new(TestBackend::new(80, 24)).unwrap();
    let item = PlannedDeletion {
        file_id: 20,
        path: "/Common documents/Comptabilite/Exercice 2025/budget-definitif.xlsx".into(),
        version_id: 2,
        created_at: 1,
        size: 1000,
        listed_at: kdvc::now(),
    };
    h.app.overlay = Overlay::Preview {
        plan: Plan {
            items: vec![item],
            files_affected: 1,
            files_checked: 1200,
            total_size: 1000,
            ..Default::default()
        },
        state: Default::default(),
    };
    let screen = h.screen();
    assert!(screen.contains("budget-definitif.xlsx"), "{screen}");
    let scan = kdvc::ui::fmt_date(h.app.drive.as_ref().unwrap().scanned_at.unwrap());
    assert!(screen.contains(&format!("au scan du {scan})")), "{screen}");
    assert!(screen.contains("libère 1000 o"), "{screen}");
}

/// Rescan où /Docs n'a pas répondu : budget.xlsx y est gardé du scan précédent.
fn rescan_without_docs(h: &mut Harness) {
    let seen = [
        file(10, 1, "Docs", 0, None),
        file(30, 1, "notes.md", 100, Some((2, 200))),
    ];
    let failed = [FailedDir {
        id: 10,
        label: "/Docs (403)".into(),
    }];
    h.app
        .db
        .replace_tree(DRIVE, &seen, &failed, kdvc::now())
        .unwrap();
    h.app.refresh().unwrap();
}

#[tokio::test]
async fn group_cleanup_skips_files_kept_from_an_older_scan() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();
    rescan_without_docs(&mut h);

    // Tout le drive : /notes.md (relu) reste, budget.xlsx (gardé) est écarté, et c'est dit.
    h.key(KeyCode::Char('2'));
    h.key(KeyCode::Char('C'));
    let Overlay::RulePicker(p) = &h.app.overlay else {
        panic!("{}", h.app.status)
    };
    assert_eq!(p.targets.iter().map(|e| e.id).collect::<Vec<_>>(), [30]);
    assert!(h.screen().contains("1 fichier(s) écarté(s)"));
    h.key(KeyCode::Esc);

    // Le dossier non relu seul : rien à nettoyer ensemble, le message dit pourquoi.
    h.key(KeyCode::Char('c'));
    assert!(matches!(h.app.overlay, Overlay::None));
    assert!(h.app.status.contains("écarté(s)"), "{}", h.app.status);
    // Le fichier choisi seul reste permis.
    h.key(KeyCode::Enter);
    h.key(KeyCode::Char('c'));
    assert!(matches!(h.app.overlay, Overlay::RulePicker(_)));
}

#[tokio::test]
async fn unreadable_number_does_not_widen_the_search() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();
    h.key(KeyCode::Char('4'));
    h.key(KeyCode::Char('/'));
    h.key(KeyCode::Tab);
    h.key(KeyCode::Tab);
    h.type_str("10,,5");
    h.key(KeyCode::Enter);
    assert!(h.app.status.contains("illisible"), "{}", h.app.status);
    assert!(h.app.search.editing && h.app.search.applied.is_none());
    assert!(h.app.search_results.is_empty());
}

#[tokio::test]
async fn interrupted_warning_survives_a_scan() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    h.app
        .db
        .log_intent(&kdvc::db::LogEntry {
            ts: kdvc::now(),
            drive_id: DRIVE,
            file_id: 30,
            path: "/notes.md".into(),
            version_id: 30,
            version_created_at: 0,
            size: 40,
            ok: false,
            error: None,
            pending: true,
        })
        .unwrap();
    h.app.select_drive(DRIVE, true).unwrap();
    assert!(h.app.scan.is_some());
    assert!(h.screen().contains("interrompue(s)"), "pendant le scan");
    h.app.on_app_event(AppEvent::ScanDone(Ok(vec![]))).unwrap();
    assert!(
        h.app.status.contains("interrompue(s)") && h.app.status.contains("Scan terminé"),
        "{}",
        h.app.status
    );
    // Redit une seule fois.
    h.app.on_app_event(AppEvent::ScanDone(Ok(vec![]))).unwrap();
    assert!(!h.app.status.contains("interrompue(s)"));
}

fn preview_of(items: Vec<PlannedDeletion>) -> Overlay {
    Overlay::Preview {
        plan: Plan {
            files_affected: items.len(),
            files_checked: items.len(),
            items,
            ..Default::default()
        },
        state: Default::default(),
    }
}

fn planned(path: String) -> PlannedDeletion {
    PlannedDeletion {
        file_id: 20,
        path,
        version_id: 2,
        created_at: 1,
        size: 1000,
        listed_at: kdvc::now(),
    }
}

#[tokio::test]
async fn preview_shows_a_file_name_with_control_characters_in_full() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();
    h.app.overlay = preview_of(vec![
        planned("/D/bilan.xlsx\n-brouillon".into()),
        planned("/D/a\u{202e}fdp.exe".into()),
    ]);
    let s = h.screen();
    assert!(s.contains("/D/bilan.xlsx\u{fffd}-brouillon"), "{s}");
    assert!(s.contains("/D/a\u{fffd}fdp.exe"), "{s}");
}

#[tokio::test]
async fn long_preview_draws_the_visible_rows_wherever_the_cursor_is() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();
    h.app.overlay = preview_of((0..2000).map(|i| planned(format!("/D/f{i:04}"))).collect());
    assert!(h.screen().contains("/D/f0000"));
    h.key(KeyCode::End);
    let s = h.screen();
    assert!(s.contains("/D/f1999") && s.contains("/D/f1980"), "{s}");
    h.key(KeyCode::Home);
    let s = h.screen();
    assert!(s.contains("/D/f0000") && s.contains("/D/f0020"), "{s}");
}

/// `key` ouvre le nettoyage depuis l'explorateur ; l'aperçu reste ouvert deux jours.
async fn confirm_two_days_later(keys: &[KeyCode]) -> Harness {
    let server = MockServer::start().await;
    mock_versions(&server, 20, budget_versions()).await;
    let mut h = Harness::new(&server, 1);
    h.app.select_drive(DRIVE, false).unwrap();
    h.key(KeyCode::Char('2'));
    for k in keys {
        h.key(*k);
    }
    h.key(KeyCode::Enter);
    h.pump(|e| matches!(e, AppEvent::PrepareDone(_))).await;
    assert!(matches!(&h.app.overlay, Overlay::Preview { plan, .. } if plan.files_checked == 1));
    h.app.drive.as_mut().unwrap().scanned_at = Some(kdvc::now() - 2 * 86_400);
    h.key(KeyCode::Enter);
    h.type_str("oui");
    h.key(KeyCode::Enter);
    h
}

#[tokio::test]
async fn preview_left_open_past_a_day_is_not_executed() {
    // Un dossier, même à un seul fichier versionné, est un lot.
    let h = confirm_two_days_later(&[KeyCode::Char('c')]).await;
    assert!(matches!(h.app.overlay, Overlay::None));
    assert!(h.app.status.contains("rescanner"), "{}", h.app.status);
    // Le même fichier choisi seul reste permis.
    let h = confirm_two_days_later(&[KeyCode::Enter, KeyCode::Char('c')]).await;
    assert!(matches!(h.app.overlay, Overlay::Executing { .. }));
}

#[tokio::test]
async fn truncated_search_says_so() {
    let server = MockServer::start().await;
    let mut h = Harness::new(&server, 1);
    let files: Vec<_> = (100..601)
        .map(|i| file(i, 1, &format!("f{i}"), 10, Some((1, 20))))
        .collect();
    h.app
        .db
        .replace_tree(DRIVE, &files, &[], kdvc::now())
        .unwrap();
    h.app.select_drive(DRIVE, false).unwrap();
    h.key(KeyCode::Char('4'));
    h.key(KeyCode::Char('/'));
    h.key(KeyCode::Enter);
    assert!(h.screen().contains("Résultats (500 premiers)"));
    h.key(KeyCode::Char('C'));
    assert!(h.screen().contains("les 500 premiers résultats"));
}
