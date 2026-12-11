use std::sync::Arc;

use tauri::State;

use crate::db::DbState;
use crate::features::{self, Feature};

use super::refresh_native_app_menu;

#[tauri::command]
pub fn reorder_bin_siblings(
    parent_id: Option<i64>,
    ordered_ids: Vec<i64>,
    db: State<'_, Arc<DbState>>,
) -> Result<(), String> {
    features::require(&db, Feature::Bins)?;
    db.reorder_bin_siblings(parent_id, &ordered_ids)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn move_bin_subtree(
    id: i64,
    parent_id: Option<i64>,
    position: usize,
    app: tauri::AppHandle,
    db: State<'_, Arc<DbState>>,
) -> Result<(), String> {
    features::require(&db, Feature::Bins)?;
    db.move_bin_subtree(id, parent_id, position)
        .map_err(|error| error.to_string())?;
    refresh_native_app_menu(&app, &db);
    Ok(())
}
