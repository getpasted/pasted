use std::collections::{HashMap, HashSet};

use rusqlite::{params, Result, Transaction};

use super::super::super::{bin_hierarchy, Bin};

pub(super) fn import_bins(tx: &Transaction<'_>, mut bins: Vec<Bin>) -> Result<HashMap<i64, i64>> {
    let parents = bins
        .iter()
        .map(|bin| (bin.id, bin.parent_id))
        .collect::<HashMap<_, _>>();
    let depth = |bin: &Bin| {
        let mut count = 0;
        let mut parent_id = bin.parent_id;
        while let Some(id) = parent_id {
            count += 1;
            parent_id = parents[&id];
        }
        count
    };
    // Pair same-named siblings in ID order on both sides, independent of display order.
    bins.sort_by_key(|bin| (depth(bin), bin.id));

    let mut bin_id_map = HashMap::new();
    let mut used_ids = HashSet::new();
    for mut bin in bins {
        if let Some(rule) = bin.smart_rule.as_mut() {
            *rule = rule.replace("\"source_app\"", "\"source\"");
            *rule = crate::smart_bins::normalize_rule_json(rule)
                .map_err(rusqlite::Error::InvalidParameterName)?;
        }
        let parent_id = bin.parent_id.map(|id| bin_id_map[&id]);
        let mut existing = tx.prepare(
            "SELECT id FROM bins WHERE name = ?1 AND COALESCE(bin_type, 'category') = ?2
             AND parent_id IS ?3 ORDER BY id",
        )?;
        let existing_ids = existing
            .query_map(params![bin.name, bin.bin_type, parent_id], |row| {
                row.get::<_, i64>(0)
            })?
            .collect::<Result<Vec<_>>>()?;
        let existing_id = existing_ids.into_iter().find(|id| !used_ids.contains(id));
        let new_id = if let Some(id) = existing_id {
            tx.execute(
                "UPDATE bins SET icon = ?1, color = ?2, smart_rule = ?3, shortcut = ?4,
                                 protect_clips = ?5, conceal_clips = ?6,
                                 sort_order = COALESCE(?7, sort_order) WHERE id = ?8",
                params![
                    bin.icon,
                    bin.color,
                    bin.smart_rule,
                    bin.shortcut,
                    bin.protect_clips,
                    bin.conceal_clips,
                    bin.sort_order,
                    id
                ],
            )?;
            id
        } else {
            let sort_order = match bin.sort_order {
                Some(order) => order,
                None => bin_hierarchy::next_sibling_order(tx, parent_id)?,
            };
            tx.execute(
                "INSERT INTO bins (name, icon, color, smart_rule, bin_type, shortcut,
                    protect_clips, conceal_clips, created_at, sort_order, parent_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    bin.name,
                    bin.icon,
                    bin.color,
                    bin.smart_rule,
                    bin.bin_type,
                    bin.shortcut,
                    bin.protect_clips,
                    bin.conceal_clips,
                    bin.created_at,
                    sort_order,
                    parent_id
                ],
            )?;
            tx.last_insert_rowid()
        };
        used_ids.insert(new_id);
        bin_id_map.insert(bin.id, new_id);
    }
    bin_hierarchy::validate_parentage(&bin_hierarchy::read_parentage(tx)?)?;
    Ok(bin_id_map)
}
