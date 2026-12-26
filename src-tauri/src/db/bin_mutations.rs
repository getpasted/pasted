use rusqlite::{params, Result};

use super::{
    bin_hierarchy::{next_sibling_order, read_parentage, validate_parentage},
    Bin, DbState,
};

impl DbState {
    pub fn create_bin_with_type(
        &self,
        name: &str,
        icon: &str,
        color: &str,
        smart_rule: Option<&str>,
        bin_type: &str,
    ) -> Result<Bin> {
        self.create_bin_with_type_and_parent(name, icon, color, smart_rule, bin_type, None)
    }

    pub fn create_bin_with_type_and_parent(
        &self,
        name: &str,
        icon: &str,
        color: &str,
        smart_rule: Option<&str>,
        bin_type: &str,
        parent_id: Option<i64>,
    ) -> Result<Bin> {
        let smart_rule = smart_rule
            .map(crate::smart_bins::normalize_rule_json)
            .transpose()
            .map_err(rusqlite::Error::InvalidParameterName)?;
        let mut conn = self.conn.lock();
        let tx = conn.transaction()?;
        let sort_order = next_sibling_order(&tx, parent_id)?;
        tx.execute(
            "INSERT INTO bins (name, icon, color, smart_rule, bin_type, parent_id, sort_order) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![name, icon, color, smart_rule, bin_type, parent_id, sort_order],
        )?;
        let id = tx.last_insert_rowid();
        validate_parentage(&read_parentage(&tx)?)?;
        let bin = tx.query_row(
            "SELECT id, name, icon, color, smart_rule, COALESCE(bin_type, 'category'), shortcut, COALESCE(protect_clips, 0), COALESCE(conceal_clips, 0), created_at, parent_id, sort_order FROM bins WHERE id = ?1",
            params![id],
            |row| {
                Ok(Bin {
                    id: row.get(0)?,
                    parent_id: row.get(10)?,
                    sort_order: Some(row.get(11)?),
                    name: row.get(1)?,
                    icon: row.get(2)?,
                    color: row.get(3)?,
                    smart_rule: row.get(4)?,
                    bin_type: row.get(5)?,
                    shortcut: row.get(6)?,
                    protect_clips: row.get(7)?,
                    conceal_clips: row.get(8)?,
                    clip_count: Some(0),
                    clip_order: Vec::new(),
                    created_at: row.get(9)?,
                })
            },
        )?;
        tx.commit()?;
        Ok(bin)
    }

    pub fn create_bin(
        &self,
        name: &str,
        icon: &str,
        color: &str,
        smart_rule: Option<&str>,
    ) -> Result<Bin> {
        self.create_bin_with_type(name, icon, color, smart_rule, "category")
    }

    pub fn create_bin_in_parent(
        &self,
        name: &str,
        icon: &str,
        color: &str,
        smart_rule: Option<&str>,
        parent_id: Option<i64>,
    ) -> Result<Bin> {
        self.create_bin_with_type_and_parent(name, icon, color, smart_rule, "category", parent_id)
    }

    pub fn update_bin(
        &self,
        id: i64,
        name: &str,
        icon: &str,
        color: &str,
        smart_rule: Option<&str>,
    ) -> Result<()> {
        let parent_id = self.get_bin(id)?.parent_id;
        self.update_bin_in_parent(id, name, icon, color, smart_rule, parent_id)
    }

    pub fn update_bin_in_parent(
        &self,
        id: i64,
        name: &str,
        icon: &str,
        color: &str,
        smart_rule: Option<&str>,
        parent_id: Option<i64>,
    ) -> Result<()> {
        let smart_rule = smart_rule
            .map(crate::smart_bins::normalize_rule_json)
            .transpose()
            .map_err(rusqlite::Error::InvalidParameterName)?;
        let mut conn = self.conn.lock();
        let tx = conn.transaction()?;
        let previous_parent: Option<i64> = tx.query_row(
            "SELECT parent_id FROM bins WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )?;
        let sort_order = if previous_parent == parent_id {
            tx.query_row(
                "SELECT sort_order FROM bins WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )?
        } else {
            next_sibling_order(&tx, parent_id)?
        };
        tx.execute(
            "UPDATE bins
             SET name = ?1, icon = ?2, color = ?3, smart_rule = ?4,
                 protect_clips = CASE WHEN ?4 IS NOT NULL THEN 0 ELSE protect_clips END,
                 conceal_clips = CASE WHEN ?4 IS NOT NULL THEN 0 ELSE conceal_clips END,
                 parent_id = ?5, sort_order = ?6
             WHERE id = ?7",
            params![name, icon, color, smart_rule, parent_id, sort_order, id],
        )?;
        validate_parentage(&read_parentage(&tx)?)?;
        tx.commit()
    }

    pub fn reorder_bin_siblings(&self, parent_id: Option<i64>, ordered_ids: &[i64]) -> Result<()> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction()?;
        let mut stmt = tx.prepare("SELECT id FROM bins WHERE parent_id IS ?1")?;
        let siblings = stmt
            .query_map(params![parent_id], |row| row.get::<_, i64>(0))?
            .collect::<Result<std::collections::HashSet<_>>>()?;
        drop(stmt);
        let requested = ordered_ids
            .iter()
            .copied()
            .collect::<std::collections::HashSet<_>>();
        if requested.len() != ordered_ids.len() || requested != siblings {
            return Err(rusqlite::Error::InvalidParameterName(
                "Bin order must contain every sibling exactly once".into(),
            ));
        }
        for (position, id) in ordered_ids.iter().enumerate() {
            tx.execute(
                "UPDATE bins SET sort_order = ?1 WHERE id = ?2",
                params![position as i64, id],
            )?;
        }
        tx.commit()
    }

    pub fn delete_bin(
        &self,
        id: i64,
        disposition: &str,
        destination_bin_id: Option<i64>,
    ) -> Result<()> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction()?;

        let (bin_name, parent_id): (String, Option<i64>) = tx.query_row(
            "SELECT name, parent_id FROM bins WHERE id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let clip_ids = {
            let mut stmt = tx.prepare(
                "SELECT id FROM clips
                 WHERE (is_trashed IS NULL OR is_trashed = 0)
                   AND (bin_id = ?1 OR id IN (SELECT clip_id FROM clip_bins WHERE bin_id = ?1))",
            )?;
            let ids = stmt
                .query_map(params![id], |row| row.get::<_, i64>(0))?
                .collect::<Result<Vec<_>>>()?;
            ids
        };

        match disposition {
            "keep" => {
                for clip_id in &clip_ids {
                    tx.execute(
                        "UPDATE clips SET bin_id = NULL WHERE id = ?1 AND bin_id = ?2",
                        params![clip_id, id],
                    )?;
                }
            }
            "trash" => {
                for clip_id in &clip_ids {
                    let changed = tx.execute(
                        "UPDATE clips
                         SET is_trashed = 1,
                             trashed_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
                         WHERE id = ?1 AND clips.id NOT IN (SELECT clip_id FROM effective_clip_protection WHERE is_protected = 1)",
                        params![clip_id],
                    )?;
                    if changed > 0 {
                        self.clear_category_bin_assignments_internal(&tx, *clip_id)?;
                    } else {
                        tx.execute(
                            "UPDATE clips SET bin_id = NULL WHERE id = ?1 AND bin_id = ?2",
                            params![clip_id, id],
                        )?;
                    }
                }
                self.enforce_trash_limit_internal(&tx)?;
            }
            "move" => {
                let destination_id = destination_bin_id.ok_or_else(|| {
                    rusqlite::Error::InvalidParameterName(
                        "A destination Bin is required when moving clips".to_string(),
                    )
                })?;
                if destination_id == id {
                    return Err(rusqlite::Error::InvalidParameterName(
                        "The destination Bin must be different from the deleted Bin".to_string(),
                    ));
                }
                let destination_exists = tx.query_row(
                    "SELECT EXISTS(
                         SELECT 1 FROM bins
                         WHERE id = ?1
                           AND (smart_rule IS NULL OR TRIM(smart_rule) = '')
                           AND COALESCE(bin_type, 'category') != 'tag'
                     )",
                    params![destination_id],
                    |row| row.get::<_, bool>(0),
                )?;
                if !destination_exists {
                    return Err(rusqlite::Error::InvalidParameterName(
                        "The destination must be another manual Bin".to_string(),
                    ));
                }
                for clip_id in &clip_ids {
                    self.clear_category_bin_assignments_internal(&tx, *clip_id)?;
                    tx.execute(
                        "INSERT OR REPLACE INTO clip_bins (clip_id, bin_id) VALUES (?1, ?2)",
                        params![clip_id, destination_id],
                    )?;
                    tx.execute(
                        "UPDATE clips SET bin_id = ?1 WHERE id = ?2",
                        params![destination_id, clip_id],
                    )?;
                }
            }
            _ => {
                return Err(rusqlite::Error::InvalidParameterName(
                    "Unknown Bin deletion outcome".to_string(),
                ));
            }
        }

        let first_order = next_sibling_order(&tx, parent_id)?;
        let children = {
            let mut stmt =
                tx.prepare("SELECT id FROM bins WHERE parent_id = ?1 ORDER BY sort_order, id")?;
            let rows = stmt
                .query_map(params![id], |row| row.get::<_, i64>(0))?
                .collect::<Result<Vec<_>>>()?;
            rows
        };
        for (offset, child_id) in children.into_iter().enumerate() {
            tx.execute(
                "UPDATE bins SET parent_id = ?1, sort_order = ?2 WHERE id = ?3",
                params![parent_id, first_order + offset as i64, child_id],
            )?;
        }
        tx.execute("DELETE FROM clip_bins WHERE bin_id = ?1", params![id])?;
        tx.execute("DELETE FROM bins WHERE id = ?1", params![id])?;
        let outcome = match disposition {
            "trash" => "moved its clips to Trash",
            "move" => "moved its clips to another Bin",
            _ => "kept its clips in No Bin",
        };
        self.log_activity_internal(
            &tx,
            "bin_deleted",
            &format!(
                "Deleted Bin \"{}\" and {} ({} clips)",
                bin_name,
                outcome,
                clip_ids.len()
            ),
        )?;
        tx.commit()
    }
}
