use crate::{
    app_lock::AppLockState,
    db::{agent_share::Scope, DbState},
};
use std::sync::Arc;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn preview_agent_share(
    scope: Scope,
    db: State<'_, Arc<DbState>>,
    lock: State<'_, Arc<AppLockState>>,
) -> Result<serde_json::Value, String> {
    let db = db.inner().clone();
    let lock = lock.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if lock.is_locked() {
            return Err("agent_share_unavailable".into());
        }
        let snapshot = db.agent_snapshot(&scope)?;
        let digest = snapshot.digest()?;
        if lock.is_locked() {
            return Err("agent_share_unavailable".into());
        }
        Ok(serde_json::json!({"clips": snapshot.clips, "digest": digest}))
    })
    .await
    .map_err(|_| "agent_share_unavailable")?
}

#[tauri::command]
pub async fn save_agent_share(
    app: AppHandle,
    scope: Scope,
    digest: String,
    db: State<'_, Arc<DbState>>,
    lock: State<'_, Arc<AppLockState>>,
) -> Result<bool, String> {
    if lock.is_locked() {
        return Err("agent_share_unavailable".into());
    }
    let Some(file) = app
        .dialog()
        .file()
        .set_file_name("pasted-agent.json")
        .add_filter("JSON", &["json"])
        .blocking_save_file()
    else {
        return Ok(false);
    };
    let db = db.inner().clone();
    let lock = lock.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let path = file.into_path().map_err(|_| "agent_share_path")?;
        let snapshot = db.reviewed_snapshot(&scope, &digest)?;
        if lock.is_locked() {
            return Err("agent_share_changed".into());
        }
        snapshot.save(&path)?;
        Ok(true)
    })
    .await
    .map_err(|_| "agent_share_unavailable")?
}
