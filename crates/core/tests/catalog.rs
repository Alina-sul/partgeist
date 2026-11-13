mod common;

use partgeist_core::models::{
    AnalysisDecision, BuildStatus, ExportFormat, ItemDraft, ItemText, JobKind, JobStatus, Language,
    NoteSource,
};

fn draft(app: &partgeist_core::Partgeist, title: &str) -> ItemDraft {
    let cat = app.category_for_path(&["Electronics".into(), "Integrated Circuits".into()], &[]).unwrap();
    ItemDraft {
        title: title.into(),
        part_number: Some("NE555P".into()),
        category_id: cat.id,
        description: "An 8-pin timer chip that produces pulses or delays.".into(),
        used_for: Some("Blinking LEDs, tone generators, timers.".into()),
        color: Some("#1E5FD8".into()),
        count: 2,
    }
}

#[test]
fn starts_with_no_categories_and_grows_them_from_proposals() {
    let (_d, app) = common::app();
    assert!(app.categories().unwrap().is_empty());
    let leaf = app.category_for_path(&["Electronics".into(), "Capacitors".into()], &[]).unwrap();
    assert_eq!(leaf.name, "Capacitors");
    assert_eq!(app.categories().unwrap().len(), 2);
}

#[test]
fn category_path_reuses_existing_and_creates_new_leaf() {
    let (_d, app) = common::app();
    let leaf = app.category_for_path(&["Electronics".into(), "Integrated Circuits".into()], &[]).unwrap();
    let before = app.categories().unwrap().len();
    assert_eq!(
        app.category_for_path(&["Electronics".into(), "Integrated Circuits".into()], &[]).unwrap().id,
        leaf.id
    );
    assert_eq!(app.categories().unwrap().len(), before);
    let new = app.category_for_path(&["Electronics".into(), "Weird Widgets".into()], &[]).unwrap();
    assert_ne!(new.id, leaf.id);
    assert_eq!(app.categories().unwrap().len(), before + 1);
    let trail = app.category_trail(&new.id).unwrap();
    assert_eq!(trail.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Electronics", "Weird Widgets"]);
}

#[test]
fn item_lifecycle_counts_notes_and_search() {
    let (_d, app) = common::app();
    let item = app.db().insert_item(&draft(&app, "NE555 timer IC")).unwrap();
    assert_eq!(item.count, 2);

    let item = app.adjust_count(&item.id, -5).unwrap();
    assert_eq!(item.count, 0, "count never goes negative");

    app.add_note(&item.id, "Pin 1 is ground, notch marks pin 1.", NoteSource::User).unwrap();
    let hits = app.search("notch").unwrap();
    assert_eq!(hits.len(), 1, "notes are searchable");
    assert!(app.search("tim").unwrap().iter().any(|h| h.id == item.id), "prefix match");
    assert!(app.search("blink led").unwrap().iter().any(|h| h.id == item.id), "used_for is searchable");
    assert!(app.search("zzzz").unwrap().is_empty());

    let electronics = app.categories().unwrap().into_iter().find(|c| c.name == "Electronics").unwrap();
    assert_eq!(app.items_in_category(&electronics.id).unwrap().len(), 1, "parent lists subtree items");

    app.delete_item(&item.id).unwrap();
    assert!(app.item(&item.id).is_err());
    assert!(app.search("timer").unwrap().is_empty());
}

#[test]
fn used_for_may_be_empty_for_simple_items() {
    let (_d, app) = common::app();
    let mut d = draft(&app, "Phillips screwdriver");
    d.used_for = Some("   ".into());
    let item = app.db().insert_item(&d).unwrap();
    assert_eq!(item.used_for, None);
}

#[test]
fn staged_photo_is_removed_on_merge_and_sketch_is_queued_once() {
    let (dir, app) = common::app();
    let photo = dir.path().join("photo.png");
    common::fake_photo(&photo);

    let staged = app.import_photo(&photo).unwrap();
    assert!(std::path::Path::new(&staged).starts_with(app.paths().photos_dir()));
    let job = app.start_analysis(std::slice::from_ref(&staged)).unwrap();
    assert_eq!(job.photo_path.as_deref(), Some(staged.as_str()));

    let existing = app.db().insert_item(&draft(&app, "NE555 timer IC")).unwrap();
    let merged = app
        .resolve_analysis(&job.id, AnalysisDecision::Merge { item_id: existing.id.clone(), quantity: 3 })
        .unwrap()
        .unwrap();
    assert_eq!(merged.count, 5);
    assert!(!std::path::Path::new(&staged).exists(), "staged photo deleted");
    let sketches: Vec<_> =
        app.recent_jobs(10).unwrap().into_iter().filter(|j| j.kind == JobKind::Sketch).collect();
    assert_eq!(sketches.len(), 1, "item without a blueprint gets one sketch job");
    assert_eq!(sketches[0].item_id.as_deref(), Some(existing.id.as_str()));

    app.db().set_sketch_path(&existing.id, "/tmp/x.svg").unwrap();
    let job = app.start_analysis(&[app.import_photo(&photo).unwrap()]).unwrap();
    app.resolve_analysis(&job.id, AnalysisDecision::Merge { item_id: existing.id.clone(), quantity: 1 })
        .unwrap();
    let sketches = app.recent_jobs(10).unwrap().into_iter().filter(|j| j.kind == JobKind::Sketch).count();
    assert_eq!(sketches, 1, "merging into an item that has a blueprint draws nothing");
}

#[test]
fn creating_an_item_queues_its_blueprint_and_discard_deletes_the_photo() {
    let (dir, app) = common::app();
    let photo = dir.path().join("photo.png");
    common::fake_photo(&photo);

    let staged = app.import_photo(&photo).unwrap();
    let job = app.start_analysis(std::slice::from_ref(&staged)).unwrap();
    let item = app
        .resolve_analysis(&job.id, AnalysisDecision::Create { draft: draft(&app, "NE555 timer IC") })
        .unwrap()
        .unwrap();
    assert!(item.sketch_path.is_none());
    let sketch = app.recent_jobs(10).unwrap().into_iter().find(|j| j.kind == JobKind::Sketch).unwrap();
    assert_eq!(sketch.item_id.as_deref(), Some(item.id.as_str()));
    assert!(!std::path::Path::new(&staged).exists());

    let staged = app.import_photo(&photo).unwrap();
    let job = app.start_analysis(std::slice::from_ref(&staged)).unwrap();
    assert!(app.resolve_analysis(&job.id, AnalysisDecision::Discard).unwrap().is_none());
    assert!(!std::path::Path::new(&staged).exists());
}

#[test]
fn deleting_an_item_removes_its_blueprint_folder() {
    let (_d, app) = common::app();
    let item = app.db().insert_item(&draft(&app, "NE555 timer IC")).unwrap();
    let path = partgeist_core::images::write_sketch(app.paths(), &item.id, "<svg></svg>").unwrap();
    assert!(path.exists());
    app.delete_item(&item.id).unwrap();
    assert!(!app.paths().item_image_dir(&item.id).exists());
}

#[test]
fn builds_track_items() {
    let (_d, app) = common::app();
    let item = app.db().insert_item(&draft(&app, "NE555 timer IC")).unwrap();
    let build = app.create_build("Atari punk console", "two 555s and a speaker").unwrap();
    app.set_build_item(&build.id, &item.id, 2).unwrap();
    assert_eq!(app.build_items(&build.id).unwrap()[0].quantity, 2);
    assert_eq!(app.builds_using_item(&item.id).unwrap()[0].1, 2);
    app.set_build_item(&build.id, &item.id, 0).unwrap();
    assert!(app.build_items(&build.id).unwrap().is_empty());
}

#[test]
fn marking_a_build_built_takes_parts_from_stock_and_back() {
    let (_d, app) = common::app();
    let item = app.db().insert_item(&draft(&app, "NE555 timer IC")).unwrap();
    let build = app.create_build("Atari punk console", "").unwrap();
    app.set_build_item(&build.id, &item.id, 5).unwrap();

    let built = app.set_build_status(&build.id, BuildStatus::Built).unwrap();
    assert_eq!(built.status, BuildStatus::Built);
    assert_eq!(app.item(&item.id).unwrap().count, 0, "2 in stock, 5 used → clamps at 0");
    assert!(app.set_build_item(&build.id, &item.id, 1).is_err(), "built builds are frozen");

    app.set_build_status(&build.id, BuildStatus::Built).unwrap();
    assert_eq!(app.item(&item.id).unwrap().count, 0, "idempotent");
    app.set_build_status(&build.id, BuildStatus::Planned).unwrap();
    assert_eq!(app.item(&item.id).unwrap().count, 5, "reopening returns the parts");
}

#[test]
fn export_json_and_csv() {
    let (dir, app) = common::app();
    let item = app.db().insert_item(&draft(&app, "NE555 timer, \"the classic\"")).unwrap();
    app.add_note(&item.id, "pin 1 is ground", NoteSource::User).unwrap();

    let json_path = dir.path().join("out.json");
    app.export_catalogue(ExportFormat::Json, &json_path).unwrap();
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json_path).unwrap()).unwrap();
    assert_eq!(v["items"][0]["categoryPath"][1], "Integrated Circuits");
    assert_eq!(v["items"][0]["notes"][0]["body"], "pin 1 is ground");

    let csv_path = dir.path().join("out.csv");
    app.export_catalogue(ExportFormat::Csv, &csv_path).unwrap();
    let csv = std::fs::read_to_string(&csv_path).unwrap();
    assert!(csv.starts_with("title,part_number,category,count,"));
    assert!(csv.contains("\"NE555 timer, \"\"the classic\"\"\",NE555P,Electronics > Integrated Circuits,2,"));
}

#[test]
fn old_database_is_migrated() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("partgeist.db");
    {
        let conn = rusqlite::Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE schema_version (version INTEGER NOT NULL); INSERT INTO schema_version VALUES (1);
             CREATE TABLE builds (id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT NOT NULL DEFAULT '', created_at TEXT NOT NULL);
             INSERT INTO builds VALUES ('b1', 'old build', '', '2026-01-01');
             CREATE TABLE categories (id TEXT PRIMARY KEY, parent_id TEXT REFERENCES categories(id) ON DELETE CASCADE,
                 name TEXT NOT NULL, sort INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL, UNIQUE (parent_id, name));
             INSERT INTO categories VALUES ('c1', NULL, 'Electronics', 0, '2026-01-01');
             INSERT INTO categories VALUES ('c2', 'c1', 'Integrated Circuits', 0, '2026-01-01');
             INSERT INTO categories VALUES ('c3', 'c1', 'Resistors', 0, '2026-01-01');
             INSERT INTO categories VALUES ('c4', NULL, 'Tools', 0, '2026-01-01');
             CREATE TABLE items (id TEXT PRIMARY KEY, category_id TEXT NOT NULL REFERENCES categories(id), title TEXT NOT NULL,
                 part_number TEXT, description TEXT NOT NULL DEFAULT '', used_for TEXT, identifiers TEXT NOT NULL DEFAULT '[]',
                 deep_dive TEXT, count INTEGER NOT NULL DEFAULT 1, primary_image_id TEXT, created_at TEXT NOT NULL, updated_at TEXT NOT NULL);
             INSERT INTO items VALUES ('i1', 'c2', 'NE555 timer IC', 'NE555P', 'A timer chip.', 'Blinking LEDs.', '[\"8-pin DIP\"]', NULL, 2, 'img1', '2026-01-01', '2026-01-01');
             CREATE TABLE images (id TEXT PRIMARY KEY, item_id TEXT, original_path TEXT NOT NULL, analysis_path TEXT NOT NULL,
                 thumb_path TEXT NOT NULL, sketch_path TEXT NOT NULL, created_at TEXT NOT NULL);
             INSERT INTO images VALUES ('img1', 'i1', '/o', '/a', '/t', '/s', '2026-01-01');
             CREATE TABLE jobs (id TEXT PRIMARY KEY, kind TEXT NOT NULL, status TEXT NOT NULL, item_id TEXT, image_id TEXT,
                 input TEXT NOT NULL, output TEXT, error TEXT, pid INTEGER, cost_usd REAL, input_tokens INTEGER, output_tokens INTEGER,
                 created_at TEXT NOT NULL, updated_at TEXT NOT NULL);
             CREATE VIRTUAL TABLE items_fts USING fts5(item_id UNINDEXED, title, part_number, description, used_for, identifiers, notes);",
        )
        .unwrap();
    }
    let app =
        partgeist_core::Partgeist::open_without_worker(partgeist_core::paths::Paths::at(dir.path()).unwrap())
            .unwrap();
    assert_eq!(app.build("b1").unwrap().status, BuildStatus::Planned);
    let item = app.item("i1").unwrap();
    assert_eq!(item.count, 2);
    assert!(item.sketch_path.is_none(), "old photos are dropped; the blueprint is drawn on demand");
    assert_eq!(app.search("blinking").unwrap()[0].id, "i1", "search index rebuilt");
    let names: Vec<String> = app.categories().unwrap().into_iter().map(|c| c.name).collect();
    assert_eq!(names, vec!["Electronics", "Integrated Circuits"], "empty seeded categories removed");
    assert!(app.categories().unwrap().iter().all(|c| c.name_he.is_none()), "v7 column added, empty");
}

#[test]
fn settings_round_trip() {
    let (_d, app) = common::app();
    let mut s = app.settings().unwrap();
    assert_eq!(s.theme, "system");
    assert_eq!(s.model_analyze, "sonnet");
    s.model_chat = "sonnet".into();
    s.chat_web_tools = true;
    let saved = app.save_settings(&s).unwrap();
    assert_eq!(saved.model_chat, "sonnet");
    assert!(saved.chat_web_tools);
}

#[test]
fn items_remember_their_language_and_show_cached_translations() {
    let (_d, app) = common::app();
    let item = app.db().insert_item(&draft(&app, "NE555 timer IC")).unwrap();
    assert_eq!(item.language, Language::En);
    assert!(item.display.is_none());

    let mut s = app.settings().unwrap();
    s.language = Language::He;
    app.save_settings(&s).unwrap();
    assert!(app.item(&item.id).unwrap().display.is_none(), "nothing cached yet");
    let job = app.request_translation(&item.id).unwrap().expect("translation queued");
    assert_eq!(job.kind, JobKind::Translate);
    assert!(app.request_translation(&item.id).unwrap().is_none(), "no duplicate while in flight");

    let he = ItemText {
        title: "שבב טיימר NE555".into(), description: "שבב תזמון.".into(), used_for: None
    };
    app.db().set_translation(&item.id, Language::He, &he).unwrap();
    let shown = app.item(&item.id).unwrap();
    assert_eq!(shown.title, "NE555 timer IC", "source text untouched");
    assert_eq!(shown.display.as_ref().map(|t| t.title.as_str()), Some("שבב טיימר NE555"));
    assert_eq!(app.recent_items(5).unwrap()[0].title, "שבב טיימר NE555", "grids show the translation");

    app.update_item(&item.id, &draft(&app, "NE555 timer IC v2")).unwrap();
    assert!(app.item(&item.id).unwrap().display.is_none(), "editing drops stale translations");

    s.language = Language::En;
    app.save_settings(&s).unwrap();
    assert!(app.request_translation(&item.id).unwrap().is_none(), "same language: nothing to do");
}

#[test]
fn rewrite_replaces_source_text_and_drops_translations() {
    let (_d, app) = common::app();
    let item = app.db().insert_item(&draft(&app, "NE555 timer IC")).unwrap();
    let he = ItemText { title: "שבב".into(), description: "ד".into(), used_for: None };
    app.db().set_translation(&item.id, Language::He, &he).unwrap();

    let job = app.request_rewrite(&item.id).unwrap().expect("rewrite queued");
    assert_eq!(job.kind, JobKind::Rewrite);
    assert!(app.request_rewrite(&item.id).unwrap().is_none(), "no duplicate while in flight");

    let simple = ItemText {
        title: "NE555 timer IC".into(),
        description: "A chip that keeps time.\n\nIt uses a [[capacitor]].".into(),
        used_for: Some("Blinking an LED.".into()),
    };
    app.db().set_item_text(&item.id, &simple).unwrap();
    let it = app.item(&item.id).unwrap();
    assert_eq!(it.description, simple.description);
    assert_eq!(it.used_for.as_deref(), Some("Blinking an LED."));
    assert!(!app.db().has_translation(&item.id, Language::He).unwrap(), "stale translation dropped");
    assert_eq!(app.search("capacitor").unwrap().len(), 1, "search index follows the new text");
}

#[test]
fn several_photos_make_one_job_and_all_are_removed_on_resolve() {
    let (dir, app) = common::app();
    let a = dir.path().join("front.png");
    let b = dir.path().join("back.png");
    common::fake_photo(&a);
    common::fake_photo(&b);
    let staged = vec![app.import_photo(&a).unwrap(), app.import_photo(&b).unwrap()];
    let job = app.start_analysis(&staged).unwrap();
    assert_eq!(job.photo_path.as_deref(), Some(staged[0].as_str()), "first photo is the thumbnail");
    app.resolve_analysis(&job.id, AnalysisDecision::Discard).unwrap();
    assert!(staged.iter().all(|p| !std::path::Path::new(p).exists()), "every staged photo deleted");
    assert!(app.start_analysis(&[]).is_err());

    let loose = app.import_photo(&a).unwrap();
    app.discard_photo(&loose).unwrap();
    assert!(!std::path::Path::new(&loose).exists());
    assert!(app.discard_photo(a.to_str().unwrap()).is_err(), "only staged photos can be discarded");
}

#[test]
fn cancelling_a_queued_job_marks_it_failed_and_retry_requeues_it() {
    let (_d, app) = common::app();
    let item = app.db().insert_item(&draft(&app, "NE555 timer IC")).unwrap();
    let job = app.request_sketch(&item.id).unwrap();
    let cancelled = app.cancel_job(&job.id).unwrap();
    assert_eq!(cancelled.status, JobStatus::Failed);
    assert_eq!(cancelled.error.as_deref(), Some("cancelled"));
    assert_eq!(app.cancel_job(&job.id).unwrap().status, JobStatus::Failed, "idempotent");
    assert_eq!(app.retry_job(&job.id).unwrap().status, JobStatus::Queued);
}

#[test]
fn reidentify_queues_a_new_job_on_the_same_photos_with_the_note() {
    let (dir, app) = common::app();
    let photo = dir.path().join("photo.png");
    common::fake_photo(&photo);
    let staged = app.import_photo(&photo).unwrap();
    let first = app.start_analysis(std::slice::from_ref(&staged)).unwrap();
    assert!(app.reidentify(&first.id, "  ").is_err(), "a note is required");
    let again = app.reidentify(&first.id, "wrong colour").unwrap();
    assert_ne!(again.id, first.id);
    assert_eq!(again.kind, JobKind::Analyze);
    assert_eq!(again.photo_path.as_deref(), Some(staged.as_str()));
    assert!(std::path::Path::new(&staged).exists(), "photos survive until the new job is resolved");
    let input: serde_json::Value = app.db().get_job_row(&again.id).unwrap().input;
    assert_eq!(input["correction"]["note"], "wrong colour");
}

#[test]
fn category_paths_carry_hebrew_names_and_backfill_old_rows() {
    let (_d, app) = common::app();
    let old = app.db().insert_category(None, "Electronics", None).unwrap();
    assert!(old.name_he.is_none());
    let path = ["Electronics".to_string(), "Power Modules".to_string()];
    let leaf = app.category_for_path(&path, &["אלקטרוניקה".into(), "מודולי כוח".into()]).unwrap();
    assert_eq!(leaf.name, "Power Modules");
    assert_eq!(leaf.name_he.as_deref(), Some("מודולי כוח"));
    assert_eq!(app.db().get_category(&old.id).unwrap().name_he.as_deref(), Some("אלקטרוניקה"), "backfilled");
    assert_eq!(
        app.category_for_path(&path, &[]).unwrap().id,
        leaf.id,
        "same path without Hebrew reuses the node"
    );

    let mut s = app.settings().unwrap();
    s.language = Language::He;
    app.save_settings(&s).unwrap();
    app.rename_category(&leaf.id, "ספקים").unwrap();
    let renamed = app.db().get_category(&leaf.id).unwrap();
    assert_eq!(renamed.name, "Power Modules", "the English key is untouched");
    assert_eq!(renamed.name_he.as_deref(), Some("ספקים"), "Hebrew mode renames the label");
}

#[test]
fn switching_language_queues_translations_for_every_item_that_lacks_one() {
    let (_d, app) = common::app();
    let a = app.db().insert_item(&draft(&app, "NE555 timer IC")).unwrap();
    let b = app.db().insert_item(&draft(&app, "10 kΩ resistor")).unwrap();
    assert!(app.request_missing_translations().unwrap().is_empty(), "same language: nothing to do");

    let mut s = app.settings().unwrap();
    s.language = Language::He;
    app.save_settings(&s).unwrap();
    let he = ItemText { title: "נגד".into(), description: "ד".into(), used_for: None };
    app.db().set_translation(&b.id, Language::He, &he).unwrap();
    let queued = app.request_missing_translations().unwrap();
    assert_eq!(queued.len(), 1, "only the item without a cached Hebrew text");
    assert_eq!(queued[0].item_id.as_deref(), Some(a.id.as_str()));
    assert!(app.request_missing_translations().unwrap().is_empty(), "no duplicate while in flight");
}
