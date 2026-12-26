use std::collections::{HashMap, HashSet};

use rusqlite::{params, Connection, Result};

use super::Bin;

pub(super) const MAX_BIN_DEPTH: usize = 8;

// Only legacy transfers omit this field. A present order must be an integer, including zero.
pub(super) fn deserialize_order<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Option<i64>, D::Error> {
    <i64 as serde::Deserialize>::deserialize(deserializer).map(Some)
}

#[cfg(any(feature = "gui", test))]
pub(crate) fn bin_path(bin: &Bin, bins: &[Bin]) -> String {
    let by_id = bins
        .iter()
        .map(|entry| (entry.id, entry))
        .collect::<HashMap<_, _>>();
    let mut names = vec![bin.name.as_str()];
    let mut parent_id = bin.parent_id;
    while let Some(id) = parent_id {
        let Some(parent) = by_id.get(&id) else { break };
        names.insert(0, &parent.name);
        parent_id = parent.parent_id;
    }
    names.join(" / ")
}

fn invalid_hierarchy(message: &str) -> rusqlite::Error {
    rusqlite::Error::InvalidParameterName(message.to_string())
}

pub(super) fn validate_parentage(parents: &[(i64, Option<i64>)]) -> Result<()> {
    let by_id = parents.iter().copied().collect::<HashMap<_, _>>();
    if by_id.len() != parents.len() {
        return Err(invalid_hierarchy("Bin hierarchy contains duplicate IDs"));
    }
    for &(id, _) in parents {
        let mut seen = HashSet::new();
        let mut current = Some(id);
        let mut depth = 0;
        while let Some(bin_id) = current {
            if !seen.insert(bin_id) {
                return Err(invalid_hierarchy("Bin hierarchy contains a cycle"));
            }
            depth += 1;
            if depth > MAX_BIN_DEPTH {
                return Err(invalid_hierarchy(
                    "Bin hierarchy exceeds the supported depth",
                ));
            }
            current = *by_id
                .get(&bin_id)
                .ok_or_else(|| invalid_hierarchy("Bin hierarchy references a missing parent"))?;
        }
    }
    Ok(())
}

pub(super) fn read_parentage(conn: &Connection) -> Result<Vec<(i64, Option<i64>)>> {
    let mut stmt = conn.prepare("SELECT id, parent_id FROM bins")?;
    let rows = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect();
    rows
}

pub(super) fn next_sibling_order(conn: &Connection, parent_id: Option<i64>) -> Result<i64> {
    conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM bins WHERE parent_id IS ?1",
        params![parent_id],
        |row| row.get(0),
    )
}

pub(super) fn sort_bins_tree(bins: &mut Vec<Bin>) -> Result<()> {
    validate_parentage(
        &bins
            .iter()
            .map(|bin| (bin.id, bin.parent_id))
            .collect::<Vec<_>>(),
    )?;
    let mut children = HashMap::<Option<i64>, Vec<Bin>>::new();
    for bin in bins.drain(..) {
        children.entry(bin.parent_id).or_default().push(bin);
    }
    for siblings in children.values_mut() {
        siblings.sort_by_key(|bin| (bin.sort_order, bin.id));
    }
    fn append(
        parent_id: Option<i64>,
        children: &mut HashMap<Option<i64>, Vec<Bin>>,
        output: &mut Vec<Bin>,
    ) {
        if let Some(siblings) = children.remove(&parent_id) {
            for bin in siblings {
                let id = bin.id;
                output.push(bin);
                append(Some(id), children, output);
            }
        }
    }
    append(None, &mut children, bins);
    Ok(())
}
