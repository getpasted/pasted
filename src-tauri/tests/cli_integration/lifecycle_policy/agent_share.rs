use super::super::support::*;
use std::{fs, path::Path};

fn copy(db: &Path, text: &str) -> String {
    success_json_with_stdin(db, &["copy", "--json"], text)["id"].to_string()
}

#[test]
fn selected_text_only_in_order_and_no_overwrite() {
    let db = temporary_path("share", "db");
    let path = db.with_extension("json");
    let long = "日本語".repeat(500);
    let first = copy(&db, &long);
    let second = copy(&db, "a\nb");
    copy(&db, "outside the selection");
    let ids = format!("{second},{first}");
    let args = [
        "agent",
        "export",
        path.to_str().unwrap(),
        "--ids",
        &ids,
        "--yes",
        "--json",
    ];
    assert_eq!(
        success_json(&db, &args),
        serde_json::json!({"schemaVersion":1,"count":2})
    );
    let expected = fs::read(&path).unwrap();
    let payload: Value = serde_json::from_slice(&expected).unwrap();
    assert_eq!(
        payload,
        serde_json::json!({"format":"pasted.agent.v1","clips":["a\nb",long]})
    );
    assert!(!run(&db, &args).status.success());
    assert_eq!(fs::read(&path).unwrap(), expected);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
    }
    fs::remove_file(path).unwrap();
    clean_database(&db);
}

#[test]
fn smart_bin_share_respects_scope_concealment_and_trash() {
    let db = temporary_path("agent-bin", "db");
    let path = db.with_extension("json");
    let rule = r#"{"version":1,"match":"all","conditions":[{"type":"content_type","operator":"is","value":"link"}]}"#;
    let bin = success_json(
        &db,
        &[
            "bin",
            "create",
            "--name",
            "Links",
            "--smart-rule-json",
            rule,
            "--json",
        ],
    )["id"]
        .to_string();
    let child = success_json(
        &db,
        &[
            "bin",
            "create",
            "--name",
            "Child",
            "--parent-id",
            &bin,
            "--json",
        ],
    )["id"]
        .to_string();
    let other = copy(&db, "not a link");
    success_json(&db, &["clip", "assign", &child, &other, "--json"]);
    copy(&db, "https://example.org/");
    let hidden = copy(&db, "https://example.org/hidden");
    let deleted = copy(&db, "https://example.org/trash");
    success_json(&db, &["clip", "conceal", &hidden, "--json"]);
    success_json(&db, &["clip", "trash", &deleted, "--json"]);
    let args = [
        "agent",
        "export",
        path.to_str().unwrap(),
        "--bin",
        &bin,
        "--yes",
        "--json",
    ];
    assert_eq!(success_json(&db, &args)["count"], 1);
    copy(&db, "https://example.org/future");
    let snapshot: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        snapshot["clips"],
        serde_json::json!(["https://example.org/"])
    );
    fs::remove_file(path).unwrap();
    clean_database(&db);
}

#[test]
fn share_requires_one_scope_and_explicit_approval() {
    let db = temporary_path("agent-invalid", "db");
    let path = db.with_extension("json");
    let clip = copy(&db, "unshared");
    let oversized = copy(&db, &"z".repeat(256 * 1024));
    for options in [
        vec!["--yes"],
        vec!["--ids", &clip],
        vec!["--ids", &clip, "--bin", "1", "--yes"],
        vec!["--bin", "9999999", "--yes"],
        vec!["--ids", "1,1", "--yes"],
        vec!["--ids", "0", "--yes"],
        vec!["--ids", &oversized, "--yes"],
    ] {
        let mut args = vec!["agent", "export", path.to_str().unwrap()];
        args.extend(options);
        let output = run(&db, &args);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(!path.exists());
    }
    clean_database(&db);
}
