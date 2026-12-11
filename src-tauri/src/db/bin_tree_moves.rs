use rusqlite::{params, Result};

use super::{
    bin_hierarchy::{read_parentage, validate_parentage},
    DbState,
};

impl DbState {
    pub fn move_bin_subtree(&self, id: i64, parent_id: Option<i64>, position: usize) -> Result<()> {
        let mut conn = self.conn.lock();
        let tx = conn.transaction()?;
        let previous_parent: Option<i64> = tx.query_row(
            "SELECT parent_id FROM bins WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )?;
        let sibling_ids = |parent: Option<i64>| -> Result<Vec<i64>> {
            let mut stmt = tx.prepare(
                "SELECT id FROM bins WHERE parent_id IS ?1 AND id != ?2 ORDER BY sort_order, id",
            )?;
            let ids = stmt
                .query_map(params![parent, id], |row| row.get(0))?
                .collect::<Result<Vec<_>>>()?;
            Ok(ids)
        };
        let mut destination = sibling_ids(parent_id)?;
        if position > destination.len() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Bin position is outside its destination siblings".into(),
            ));
        }
        tx.execute(
            "UPDATE bins SET parent_id = ?1 WHERE id = ?2",
            params![parent_id, id],
        )?;
        validate_parentage(&read_parentage(&tx)?)?;
        if previous_parent != parent_id {
            for (index, sibling_id) in sibling_ids(previous_parent)?.into_iter().enumerate() {
                tx.execute(
                    "UPDATE bins SET sort_order = ?1 WHERE id = ?2",
                    params![index as i64, sibling_id],
                )?;
            }
        }
        destination.insert(position, id);
        for (index, sibling_id) in destination.into_iter().enumerate() {
            tx.execute(
                "UPDATE bins SET sort_order = ?1 WHERE id = ?2",
                params![index as i64, sibling_id],
            )?;
        }
        tx.commit()
    }
}
