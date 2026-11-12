mod common;

use partgeist_core::models::{AnalysisDecision, BuildStatus, ExportFormat, ItemDraft, NoteSource};

fn draft(app: &partgeist_core::Partgeist, title: &str) -> ItemDraft {
    let cat = app.category_for_path(&["Electronics".into(), "Integrated Circuits".into()]).unwrap();
    ItemDraft {
        title: title.into(),
        part_number: Some("NE555P".into()),
        category_id: cat.id,
        description: "An 8-pin timer chip that produces pulses or delays.".into(),
        used_for: Some("Blinking LEDs, tone generators, timers.".into()),
        identifiers: vec!["8-pin DIP".into(), "NE555 marking".into()],
        count: 2,
    }
}

#[test]
fn seeds_default_categories() {
    let (_d, app) = common::app();
    let cats = app.categories().unwrap();
    assert!(cats.iter().any(|c| c.name == "Electronics" && c.parent_id.is_none()));
    assert!(cats.iter().any(|c| c.name == "Resistors"));
}

#[test]
fn category_path_reuses_existing_and_creates_new_leaf() {
    let (_d, app) = common::app();
    let before = app.categories().unwrap().len();
    let leaf = app.category_for_path(&["Electronics".into(), "Integrated Circuits".into()]).unwrap();
    assert_eq!(app.categories().unwrap().len(), before);
    let new = app.category_for_path(&["Electronics".into(), "Weird Widgets".into()]).unwrap();
    assert_ne!(new.id, leaf.id);
    assert_eq!(app.categories().unwrap().len(), before + 1);
    let trail = app.category_trail(&new.id).unwrap();
    assert_eq!(trail.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Electronics", "Weird Widgets"]);
}

#[test]
fn item_lifecycle_counts_notes_and_search() {
    let (_d, app) = common::app();
    let item = app.db().insert_item(&draft(&app, "NE555 timer IC"), None).unwrap();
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
    let item = app.db().insert_item(&d, None).unwrap();
    assert_eq!(item.used_for, None);
}

#[test]
fn import_photo_writes_variants_and_merge_attaches_image() {
    let (dir, app) = common::app();
    let photo = dir.path().join("photo.png");
    common::fake_photo(&photo);

    let image = app.import_photo(&photo).unwrap();
    for p in [&image.original_path, &image.analysis_path, &image.thumb_path, &image.sketch_path] {
        assert!(std::path::Path::new(p).exists(), "{p} missing");
    }
    let sketch = image::open(&image.sketch_path).unwrap().to_luma8();
    let dark = sketch.pixels().filter(|p| p[0] < 128).count();
    assert!(dark > 500, "sketch has ink");
    assert!(dark < (sketch.width() * sketch.height()) as usize / 4, "sketch is mostly paper");

    let job = app.start_analysis(&image.id).unwrap();
    let existing = app.db().insert_item(&draft(&app, "NE555 timer IC"), None).unwrap();
    let merged = app
        .resolve_analysis(&job.id, AnalysisDecision::Merge { item_id: existing.id.clone(), quantity: 3 })
        .unwrap()
        .unwrap();
    assert_eq!(merged.count, 5);
    assert_eq!(merged.primary_image_id.as_deref(), Some(image.id.as_str()));
    assert_eq!(app.item_images(&existing.id).unwrap().len(), 1);
}

#[test]
fn discard_removes_image_files() {
    let (dir, app) = common::app();
    let photo = dir.path().join("photo.png");
    common::fake_photo(&photo);
    let image = app.import_photo(&photo).unwrap();
    let job = app.start_analysis(&image.id).unwrap();
    assert!(app.resolve_analysis(&job.id, AnalysisDecision::Discard).unwrap().is_none());
    assert!(!app.paths().image_dir(&image.id).exists());
    assert!(app.image(&image.id).is_err());
}

#[test]
fn builds_track_items() {
    let (_d, app) = common::app();
    let item = app.db().insert_item(&draft(&app, "NE555 timer IC"), None).unwrap();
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
    let item = app.db().insert_item(&draft(&app, "NE555 timer IC"), None).unwrap();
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
fn add_item_photo_attaches_and_sets_primary() {
    let (dir, app) = common::app();
    let photo = dir.path().join("photo.png");
    common::fake_photo(&photo);
    let item = app.db().insert_item(&draft(&app, "NE555 timer IC"), None).unwrap();
    let image = app.add_item_photo(&item.id, &photo).unwrap();
    assert_eq!(image.item_id.as_deref(), Some(item.id.as_str()));
    assert_eq!(app.item(&item.id).unwrap().primary_image_id, Some(image.id));
}

#[test]
fn export_json_and_csv() {
    let (dir, app) = common::app();
    let item = app.db().insert_item(&draft(&app, "NE555 timer, \"the classic\""), None).unwrap();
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
             INSERT INTO builds VALUES ('b1', 'old build', '', '2026-01-01');",
        )
        .unwrap();
    }
    let app =
        partgeist_core::Partgeist::open_without_worker(partgeist_core::paths::Paths::at(dir.path()).unwrap())
            .unwrap();
    let build = app.build("b1").unwrap();
    assert_eq!(build.status, BuildStatus::Planned);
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
