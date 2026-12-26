//! Materialize only the plain text explicitly shared for this task.
use super::DbState;
use crate::features::{self, Feature};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, fs::OpenOptions, io::Write, path::Path};

const MAX_CLIPS: usize = 100;
const MAX_BYTES: usize = 256 * 1024;
const UNAVAILABLE: &str = "agent_share_unavailable";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Scope {
    ClipIds(Vec<i64>),
    BinId(i64),
}

#[derive(Serialize)]
pub struct Snapshot {
    format: &'static str,
    pub clips: Vec<String>,
}

impl Snapshot {
    fn encode(&self) -> Result<Vec<u8>, String> {
        let bytes = serde_json::to_vec(self).map_err(|_| UNAVAILABLE)?;
        if bytes.len() > MAX_BYTES {
            return Err("agent_share_limit".into());
        }
        Ok(bytes)
    }

    pub fn digest(&self) -> Result<String, String> {
        Ok(crate::hashing::finalize_sha256_hex(
            Sha256::new_with_prefix(self.encode()?),
        ))
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let bytes = self.encode()?;
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(path).map_err(|_| "agent_share_path")?;
        if file
            .write_all(&bytes)
            .and_then(|_| file.sync_all())
            .is_err()
        {
            drop(file);
            let _ = std::fs::remove_file(path);
            return Err("agent_share_path".into());
        }
        Ok(())
    }
}

impl DbState {
    #[cfg(any(feature = "gui", test))]
    pub(crate) fn reviewed_snapshot(
        &self,
        scope: &Scope,
        digest: &str,
    ) -> Result<Snapshot, String> {
        let snapshot = self.agent_snapshot(scope)?;
        if snapshot.digest()? != digest {
            return Err("agent_share_changed".into());
        }
        Ok(snapshot)
    }

    pub fn agent_snapshot(&self, scope: &Scope) -> Result<Snapshot, String> {
        if matches!(scope, Scope::BinId(_)) && !features::is_enabled(self, Feature::Bins) {
            return Err(UNAVAILABLE.into());
        }
        let mut conn = self.conn.lock();
        let tx = conn.transaction().map_err(|_| UNAVAILABLE)?;
        let clips = match scope {
            Scope::ClipIds(ids) => {
                if ids.is_empty()
                    || ids.iter().any(|id| *id <= 0)
                    || ids.len() > MAX_CLIPS
                    || ids.iter().collect::<HashSet<_>>().len() != ids.len()
                {
                    return Err("agent_share_limit".into());
                }
                let clips =
                    Self::get_clip_list_items_by_ids_internal(&tx, ids).map_err(|_| UNAVAILABLE)?;
                if clips.len() != ids.len() {
                    return Err(UNAVAILABLE.into());
                }
                clips
            }
            Scope::BinId(id) => {
                if *id <= 0
                    || !tx
                        .query_row(
                            "SELECT EXISTS(SELECT 1 FROM bins WHERE id = ?1)",
                            [id],
                            |row| row.get::<_, bool>(0),
                        )
                        .map_err(|_| UNAVAILABLE)?
                {
                    return Err(UNAVAILABLE.into());
                }
                Self::clips_page_in(&tx, Some(*id), false, Some(MAX_CLIPS as i64 + 1), None)
                    .map_err(|_| UNAVAILABLE)?
            }
        };
        if clips.len() > MAX_CLIPS {
            return Err("agent_share_limit".into());
        }

        let mut texts = Vec::new();
        let mut remaining = MAX_BYTES;
        for clip in clips {
            if clip.is_trashed
                || clip.is_concealed
                || clip.content_type != "text"
                || clip
                    .content_types
                    .iter()
                    .any(|kind| matches!(kind.as_str(), "credential" | "payment_card" | "jwt"))
            {
                continue;
            }
            // List projections are truncated. Read the original only after policy and size checks.
            let text: Option<String> = tx.query_row(
                "SELECT CASE WHEN length(CAST(text_content AS BLOB)) <= ?2 THEN text_content END
                 FROM clips WHERE id = ?1",
                params![clip.id, remaining as i64], |row| row.get(0)
            ).map_err(|_| UNAVAILABLE)?;
            let text = text.ok_or("agent_share_limit")?;
            if !text.trim().is_empty() {
                remaining -= text.len();
                texts.push(text);
            }
        }
        if texts.is_empty() {
            return Err(UNAVAILABLE.into());
        }
        let result = Snapshot {
            format: "pasted.agent.v1",
            clips: texts,
        };
        result.encode()?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tests::setup_test_db;

    #[test]
    fn changed_text_requires_another_preview() {
        let db = setup_test_db();
        let clip = db
            .save_clip("text", Some("draft"), None, None, "draft-hash", "test")
            .unwrap();
        let scope = Scope::ClipIds(vec![clip.id]);
        let digest = db.agent_snapshot(&scope).unwrap().digest().unwrap();
        assert!(db.reviewed_snapshot(&scope, &digest).is_ok());
        db.update_clip_text(clip.id, "different text").unwrap();
        assert!(db.reviewed_snapshot(&scope, &digest).is_err());
    }

    #[test]
    fn invalid_or_mixed_scopes_never_select_history() {
        let db = setup_test_db();
        for bad in [r#"{}"#, r#"{"clipIds":[1],"binId":1}"#, r#"{"all":true}"#] {
            assert!(serde_json::from_str::<Scope>(bad).is_err());
        }
        assert!(db.agent_snapshot(&Scope::ClipIds(vec![])).is_err());
        assert!(db
            .agent_snapshot(&Scope::ClipIds((1..=101).collect()))
            .is_err());
    }
}
