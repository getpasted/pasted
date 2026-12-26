use rusqlite::Result;

use super::super::super::{bin_hierarchy, Bin};

pub(super) fn validate_bins(bins: &[Bin]) -> Result<()> {
    bin_hierarchy::validate_parentage(
        &bins
            .iter()
            .map(|bin| (bin.id, bin.parent_id))
            .collect::<Vec<_>>(),
    )?;
    for bin in bins {
        if bin.sort_order.is_some_and(|order| order < 0) {
            return Err(rusqlite::Error::InvalidParameterName(
                "Transfer Bin has an invalid sibling order".into(),
            ));
        }
        if !matches!(bin.bin_type.as_str(), "category" | "tag") {
            return Err(rusqlite::Error::InvalidParameterName(format!(
                "Transfer Bin {} has an invalid type",
                bin.id
            )));
        }
        if let Some(rule) = bin.smart_rule.as_deref() {
            crate::smart_bins::parse_rule_json(rule).map_err(|error| {
                rusqlite::Error::InvalidParameterName(format!(
                    "Transfer Bin {} has an invalid smart rule: {error}",
                    bin.id
                ))
            })?;
            if bin.protect_clips {
                return Err(rusqlite::Error::InvalidParameterName(format!(
                    "Transfer Smart Bin {} cannot apply inherited protection",
                    bin.id
                )));
            }
            if bin.conceal_clips {
                return Err(rusqlite::Error::InvalidParameterName(format!(
                    "Transfer Smart Bin {} cannot apply inherited concealment",
                    bin.id
                )));
            }
        }
    }

    Ok(())
}
