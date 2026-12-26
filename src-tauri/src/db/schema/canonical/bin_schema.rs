use super::*;

pub(super) fn initialize_bin_schema(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS bins (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            icon TEXT DEFAULT 'Folder',
            color TEXT DEFAULT 'default',
            smart_rule TEXT,
            parent_id INTEGER REFERENCES bins(id),
            sort_order INTEGER NOT NULL DEFAULT 0,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;

    add_column_if_missing(conn, "bins", "parent_id", "INTEGER REFERENCES bins(id)")?;
    if !column_exists(conn, "bins", "sort_order")? {
        conn.execute(
            "ALTER TABLE bins ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
        conn.execute("UPDATE bins SET sort_order = id", [])?;
    }
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_bins_parent_order ON bins (parent_id, sort_order, id)",
        [],
    )?;

    Ok(())
}
