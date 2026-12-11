use super::super::support::*;

#[test]
fn bin_parent_flags_and_structured_output_share_the_hierarchy_contract() {
    let database = temporary_path("bin-hierarchy", "db");
    let root = success_json(&database, &["bin", "create", "--name", "Clients", "--json"]);
    let root_id = root["id"].as_i64().unwrap().to_string();
    assert!(root["parent_id"].is_null());
    let child = success_json(
        &database,
        &[
            "bin",
            "create",
            "--name",
            "Acme",
            "--parent-id",
            &root_id,
            "--json",
        ],
    );
    let child_id = child["id"].as_i64().unwrap().to_string();
    assert_eq!(child["parent_id"], root["id"]);
    let grandchild = success_json(
        &database,
        &[
            "bin",
            "create",
            "--name",
            "Logins",
            "--parent-id",
            &child_id,
            "--json",
        ],
    );
    let grandchild_id = grandchild["id"].as_i64().unwrap().to_string();
    let duplicate = success_json(&database, &["bin", "duplicate", &grandchild_id, "--json"]);
    assert_eq!(duplicate["parent_id"], child["id"]);

    let listed = success_json(&database, &["bin", "list", "--json"]);
    let positions = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|bin| bin["id"].as_i64().unwrap())
        .collect::<Vec<_>>();
    assert!(
        positions
            .iter()
            .position(|id| *id == root["id"].as_i64().unwrap())
            .unwrap()
            < positions
                .iter()
                .position(|id| *id == child["id"].as_i64().unwrap())
                .unwrap()
    );
    assert!(listed
        .as_array()
        .unwrap()
        .iter()
        .all(|bin| bin.get("parent_id").is_some()));
    let human = run(&database, &["bin", "list"]);
    assert!(String::from_utf8_lossy(&human.stdout).contains("    Logins"));

    let invalid = run(
        &database,
        &["bin", "update", &root_id, "--parent-id", &grandchild_id],
    );
    assert!(!invalid.status.success());
    assert!(
        success_json(&database, &["bin", "get", &root_id, "--json"])["bin"]["parent_id"].is_null()
    );
    let cleared = success_json(
        &database,
        &["bin", "update", &child_id, "--clear-parent", "--json"],
    );
    assert!(cleared["parent_id"].is_null());
    clean_database(&database);
}
