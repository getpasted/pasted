use super::super::*;

#[test]
fn reimport_keeps_reordered_same_named_siblings_and_their_children_distinct() {
    let db = setup_test_db();
    let root = db.create_bin("Clients", "📁", "default", None).unwrap();
    let child = |name, parent| {
        db.create_bin_in_parent(name, "📁", "default", None, Some(parent))
            .unwrap()
    };
    let first = child("Acme", root.id);
    let second = child("Acme", root.id);
    child("Invoices", first.id);
    child("Projects", second.id);
    db.update_bin_protection(first.id, true).unwrap();
    let clip = save_plain_test_clip(&db, "text", "private", "protected-sibling", "Tests");
    db.assign_to_bin(clip.id, Some(first.id)).unwrap();
    db.reorder_bin_siblings(Some(root.id), &[second.id, first.id])
        .unwrap();
    let archive = db.export_backup_json().unwrap();
    let snapshot = || serde_json::to_value(db.get_bins().unwrap()).unwrap();
    let expected = snapshot();

    for change_order in [false, true] {
        if change_order {
            db.reorder_bin_siblings(Some(root.id), &[first.id, second.id])
                .unwrap();
        }
        db.import_backup_json(&archive).unwrap();
        assert!(db.get_bin(first.id).unwrap().protect_clips);
        assert!(!db.get_bin(second.id).unwrap().protect_clips);
        let imported = db.get_clip_by_id(clip.id).unwrap();
        assert_eq!(imported.bin_id, Some(first.id));
        assert!(imported.is_protected);
        assert_eq!(snapshot(), expected);
    }
}

#[test]
fn legacy_transfer_preserves_custom_order_and_appends_new_bins_only_once() {
    let db = setup_test_db();
    db.create_bin("First", "📁", "default", None).unwrap();
    db.create_bin("Second", "📁", "default", None).unwrap();
    let mut legacy: serde_json::Value =
        serde_json::from_str(&db.export_backup_json().unwrap()).unwrap();
    let bins = legacy["bins"].as_array_mut().unwrap();
    for bin in bins.iter_mut() {
        let fields = bin.as_object_mut().unwrap();
        fields.remove("parent_id");
        fields.remove("sort_order");
    }
    let mut new_bin = bins.last().unwrap().clone();
    new_bin["id"] = serde_json::json!(999_999);
    new_bin["name"] = serde_json::json!("New");
    bins.push(new_bin);

    let ids = || {
        db.get_bins()
            .unwrap()
            .into_iter()
            .map(|bin| bin.id)
            .collect::<Vec<_>>()
    };
    let mut expected = ids();
    expected.reverse();
    db.reorder_bin_siblings(None, &expected).unwrap();
    db.import_backup_json(&legacy.to_string()).unwrap();
    let last = db.get_bins().unwrap().pop().unwrap();
    assert_eq!(last.name, "New");
    expected.push(last.id);
    assert_eq!(ids(), expected);
    db.import_backup_json(&legacy.to_string()).unwrap();
    assert_eq!(ids(), expected);
}

#[test]
fn transfer_rejects_invalid_explicit_bin_orders() {
    let db = setup_test_db();
    let mut archive: serde_json::Value =
        serde_json::from_str(&db.export_backup_json().unwrap()).unwrap();
    for order in serde_json::json!([null, -1, "0", 1.5]).as_array().unwrap() {
        archive["bins"][0]["sort_order"] = order.clone();
        assert!(db.import_backup_json(&archive.to_string()).is_err());
    }
}
