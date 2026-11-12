//! Catalogue export. JSON carries everything (for backup/migration); CSV is a flat item list
//! for spreadsheets.

use serde::Serialize;

use crate::db::Db;
use crate::models::{Build, BuildItem, Category, Item, Note};
use crate::Result;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemExport {
    #[serde(flatten)]
    item: Item,
    category_path: Vec<String>,
    notes: Vec<Note>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BuildExport {
    #[serde(flatten)]
    build: Build,
    items: Vec<BuildItem>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CatalogueExport {
    exported_at: String,
    categories: Vec<Category>,
    items: Vec<ItemExport>,
    builds: Vec<BuildExport>,
}

fn all_items(db: &Db) -> Result<Vec<ItemExport>> {
    let mut out = Vec::new();
    for summary in db.list_item_summaries(usize::MAX)? {
        let item = db.get_item(&summary.id)?;
        let category_path = db.category_trail(&item.category_id)?.into_iter().map(|c| c.name).collect();
        let notes = db.list_notes(&item.id)?;
        out.push(ItemExport { item, category_path, notes });
    }
    out.sort_by(|a, b| a.item.title.cmp(&b.item.title));
    Ok(out)
}

pub fn to_json(db: &Db) -> Result<String> {
    let builds = db
        .list_builds()?
        .into_iter()
        .map(|build| Ok(BuildExport { items: db.list_build_items(&build.id)?, build }))
        .collect::<Result<Vec<_>>>()?;
    let export = CatalogueExport {
        exported_at: chrono::Utc::now().to_rfc3339(),
        categories: db.list_categories()?,
        items: all_items(db)?,
        builds,
    };
    Ok(serde_json::to_string_pretty(&export)?)
}

pub fn to_csv(db: &Db) -> Result<String> {
    let mut out = String::from("title,part_number,category,count,description,used_for,identifiers,notes\n");
    for e in all_items(db)? {
        let fields = [
            e.item.title,
            e.item.part_number.unwrap_or_default(),
            e.category_path.join(" > "),
            e.item.count.to_string(),
            e.item.description,
            e.item.used_for.unwrap_or_default(),
            e.item.identifiers.join("; "),
            e.notes.into_iter().map(|n| n.body).collect::<Vec<_>>().join(" | "),
        ];
        out.push_str(&fields.iter().map(|f| csv_field(f)).collect::<Vec<_>>().join(","));
        out.push('\n');
    }
    Ok(out)
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}
