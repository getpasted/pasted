use rusqlite::{params, Result};

use super::DbState;

impl DbState {
    pub fn reorder_pinned_clips(&self, ids: Vec<i64>) -> Result<()> {
        if ids.len() > 100_000 {
            return Err(rusqlite::Error::InvalidParameterName(
                "Pinned order exceeds Pasted's safety limit".to_string(),
            ));
        }
        let requested = ids
            .iter()
            .copied()
            .collect::<std::collections::HashSet<_>>();
        if requested.len() != ids.len() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Pinned order contains duplicate clips".to_string(),
            ));
        }
        let current = self
            .get_clips(None, true)?
            .into_iter()
            .map(|clip| clip.id)
            .collect::<std::collections::HashSet<_>>();
        if requested != current {
            return Err(rusqlite::Error::InvalidParameterName(
                "Pinned order must contain every current pinned clip exactly once".to_string(),
            ));
        }
        let mut conn = self.conn.lock();
        let tx = conn.transaction()?;
        for (idx, id) in ids.iter().enumerate() {
            tx.execute(
                "UPDATE clips SET pin_order = ?1 WHERE id = ?2",
                params![idx as i32, id],
            )?;
        }
        tx.commit()
    }

    pub fn reorder_bin_clips(&self, bin_id: i64, ids: Vec<i64>) -> Result<()> {
        if ids.len() > 100_000 {
            return Err(rusqlite::Error::InvalidParameterName(
                "Bin order exceeds Pasted's safety limit".to_string(),
            ));
        }
        let unique = ids
            .iter()
            .copied()
            .collect::<std::collections::HashSet<_>>();
        if unique.len() != ids.len() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Bin order contains duplicate clips".to_string(),
            ));
        }
        let current_ids = self
            .get_clips(Some(bin_id), false)?
            .into_iter()
            .map(|clip| clip.id)
            .collect::<std::collections::HashSet<_>>();
        if current_ids != unique {
            return Err(rusqlite::Error::InvalidParameterName(
                "Bin order must contain every current clip exactly once".to_string(),
            ));
        }

        let mut conn = self.conn.lock();
        let tx = conn.transaction()?;
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM bins WHERE id = ?1)",
            params![bin_id],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        tx.execute(
            "DELETE FROM bin_clip_order WHERE bin_id = ?1",
            params![bin_id],
        )?;
        for (position, clip_id) in ids.iter().enumerate() {
            tx.execute(
                "INSERT INTO bin_clip_order (bin_id, clip_id, position) VALUES (?1, ?2, ?3)",
                params![bin_id, clip_id, position as i64],
            )?;
        }
        self.log_activity_internal(
            &tx,
            "bin_clips_reordered",
            &format!("Reordered {} clips in Bin #{bin_id}", ids.len()),
        )?;
        tx.commit()
    }
}
