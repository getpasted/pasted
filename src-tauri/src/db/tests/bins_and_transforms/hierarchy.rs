use super::super::*;

#[test]
fn bin_hierarchy_rejects_invalid_moves_and_promotes_children_on_delete() {
    let db = setup_test_db();
    let root = db.create_bin("Clients", "📁", "default", None).unwrap();
    let first = db
        .create_bin_in_parent("Acme", "📁", "default", None, Some(root.id))
        .unwrap();
    let second = db
        .create_bin_in_parent("Beta", "📁", "default", None, Some(root.id))
        .unwrap();
    let grandchild = db
        .create_bin_in_parent("Logins", "📁", "default", None, Some(first.id))
        .unwrap();
    db.update_bin_protection(root.id, true).unwrap();
    let clip = save_plain_test_clip(&db, "text", "child only", "hierarchy-child", "Tests");
    db.assign_to_bin(clip.id, Some(first.id)).unwrap();
    assert!(!db.get_clip_by_id(clip.id).unwrap().is_protected);
    assert_eq!(db.get_bin(root.id).unwrap().clip_count, Some(0));

    assert!(db
        .update_bin_in_parent(root.id, "Clients", "📁", "default", None, Some(root.id))
        .is_err());
    assert!(db
        .update_bin_in_parent(
            root.id,
            "Clients",
            "📁",
            "default",
            None,
            Some(grandchild.id)
        )
        .is_err());
    assert!(db
        .update_bin_in_parent(first.id, "Acme", "📁", "default", None, Some(999_999))
        .is_err());
    assert_eq!(db.get_bin(first.id).unwrap().parent_id, Some(root.id));

    db.reorder_bin_siblings(Some(root.id), &[second.id, first.id])
        .unwrap();
    let child_names = db
        .get_bins()
        .unwrap()
        .into_iter()
        .filter(|bin| bin.parent_id == Some(root.id))
        .map(|bin| bin.name)
        .collect::<Vec<_>>();
    assert_eq!(child_names, ["Beta", "Acme"]);
    assert!(db.reorder_bin_siblings(Some(root.id), &[first.id]).is_err());

    db.delete_bin(first.id, "keep", None).unwrap();
    let promoted = db.get_bin(grandchild.id).unwrap();
    assert_eq!(promoted.parent_id, Some(root.id));
    assert_eq!(db.get_bin(second.id).unwrap().sort_order, Some(0));
}

#[test]
fn moving_a_branch_updates_parent_and_sibling_order_atomically() {
    let db = setup_test_db();
    let first = db.create_bin("First", "📁", "default", None).unwrap();
    let second = db.create_bin("Second", "📁", "default", None).unwrap();
    let third = db.create_bin("Third", "📁", "default", None).unwrap();
    let branch = db
        .create_bin_in_parent("Branch", "📁", "default", None, Some(first.id))
        .unwrap();
    let leaf = db
        .create_bin_in_parent("Leaf", "📁", "default", None, Some(branch.id))
        .unwrap();

    db.move_bin_subtree(branch.id, Some(second.id), 0).unwrap();
    assert_eq!(db.get_bin(branch.id).unwrap().parent_id, Some(second.id));
    assert_eq!(db.get_bin(leaf.id).unwrap().parent_id, Some(branch.id));
    db.move_bin_subtree(third.id, None, 0).unwrap();
    let roots = db
        .get_bins()
        .unwrap()
        .into_iter()
        .filter(|bin| bin.parent_id.is_none())
        .map(|bin| bin.id)
        .collect::<Vec<_>>();
    assert_eq!(roots.first(), Some(&third.id));
    assert!(
        roots.iter().position(|id| *id == first.id) < roots.iter().position(|id| *id == second.id)
    );

    assert!(db.move_bin_subtree(second.id, Some(leaf.id), 0).is_err());
    assert!(db.move_bin_subtree(branch.id, Some(999_999), 0).is_err());
    assert!(db.move_bin_subtree(branch.id, Some(first.id), 99).is_err());
    assert_eq!(db.get_bin(branch.id).unwrap().parent_id, Some(second.id));
}

#[test]
fn bin_hierarchy_enforces_depth_and_transfer_validation() {
    let db = setup_test_db();
    let mut parent_id = None;
    for depth in 1..=8 {
        let bin = db
            .create_bin_in_parent(&format!("Level {depth}"), "📁", "default", None, parent_id)
            .unwrap();
        parent_id = Some(bin.id);
    }
    assert!(db
        .create_bin_in_parent("Too deep", "📁", "default", None, parent_id)
        .is_err());
    let root = db
        .get_bins()
        .unwrap()
        .into_iter()
        .find(|bin| bin.name == "Level 1")
        .unwrap();
    assert!(db
        .update_bin_in_parent(root.id, "Level 1", "📁", "default", None, parent_id)
        .is_err());

    let valid = db.export_backup_json().unwrap();
    let mut invalid: serde_json::Value = serde_json::from_str(&valid).unwrap();
    let bins = invalid["bins"].as_array_mut().unwrap();
    let nested = bins
        .iter_mut()
        .find(|bin| bin["name"] == "Level 2")
        .unwrap();
    nested["parent_id"] = serde_json::json!(999_999);
    let before = db.get_bins().unwrap().len();
    assert!(db.import_backup_json(&invalid.to_string()).is_err());
    assert_eq!(db.get_bins().unwrap().len(), before);
}

#[test]
fn transfer_keeps_same_named_bins_under_different_parents() {
    let source = setup_test_db();
    let first = source.create_bin("Acme", "📁", "default", None).unwrap();
    let second = source.create_bin("Beta", "📁", "default", None).unwrap();
    source
        .create_bin_in_parent("Logins", "📁", "default", None, Some(first.id))
        .unwrap();
    source
        .create_bin_in_parent("Logins", "📁", "default", None, Some(first.id))
        .unwrap();
    source
        .create_bin_in_parent("Logins", "📁", "default", None, Some(second.id))
        .unwrap();

    let destination = setup_test_db();
    destination
        .import_backup_json(&source.export_backup_json().unwrap())
        .unwrap();
    let bins = destination.get_bins().unwrap();
    let paths = bins
        .iter()
        .filter(|bin| bin.name == "Logins")
        .map(|bin| bin_path(bin, &bins))
        .collect::<Vec<_>>();
    assert_eq!(paths, ["Acme / Logins", "Acme / Logins", "Beta / Logins"]);
}

#[test]
fn full_backup_restores_hierarchy_and_rejects_a_missing_parent() {
    let db = setup_test_db();
    let parent = db
        .create_bin("Backup parent", "📁", "default", None)
        .unwrap();
    let child = db
        .create_bin_in_parent("Backup child", "📁", "default", None, Some(parent.id))
        .unwrap();
    let backup_path = db.database_path().with_extension("pastedbackup");
    db.create_full_backup(&backup_path, None, None).unwrap();

    db.update_bin_in_parent(child.id, "Backup child", "📁", "default", None, None)
        .unwrap();
    db.restore_full_backup(&backup_path, None, None).unwrap();
    assert_eq!(db.get_bin(child.id).unwrap().parent_id, Some(parent.id));

    let corrupt = Connection::open(&backup_path).unwrap();
    corrupt.pragma_update(None, "foreign_keys", "OFF").unwrap();
    corrupt
        .execute(
            "UPDATE bins SET parent_id = 999999 WHERE id = ?1",
            params![child.id],
        )
        .unwrap();
    drop(corrupt);
    assert!(db.restore_full_backup(&backup_path, None, None).is_err());
    assert_eq!(db.get_bin(child.id).unwrap().parent_id, Some(parent.id));
}
