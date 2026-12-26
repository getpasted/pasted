use super::super::support::*;

#[test]
fn copy_and_add_read_piped_text_with_json_output() {
    let database = temporary_path("copy-json", "db");
    for (command, text) in [("copy", "first@example.com"), ("add", "second@example.com")] {
        let saved = success_json_with_stdin(&database, &[command, "--json"], &format!("{text}\n"));
        let id = saved["id"].as_i64().expect("saved clip ID").to_string();
        let clip = success_json(&database, &["clip", "get", &id, "--json"]);
        assert_eq!(clip["text_content"], text);
        assert_eq!(saved["contentTypes"][0], "email");
    }
    clean_database(&database);
}

#[test]
fn copy_prefers_explicit_text_and_recognizes_only_the_json_flag() {
    let database = temporary_path("copy-argument", "db");
    for (args, expected) in [
        (["copy", "--example", "--json"], "--example"),
        (["copy", "--json", "second"], "second"),
    ] {
        let saved = success_json_with_stdin(&database, &args, "unused");
        let clip = success_json(
            &database,
            &["clip", "get", &saved["id"].to_string(), "--json"],
        );
        assert_eq!(clip["text_content"], expected);
    }
    clean_database(&database);
}

#[test]
fn copy_rejects_empty_or_oversized_piped_text_without_saving_the_flag() {
    let database = temporary_path("copy-limits", "db");
    success_json(
        &database,
        &["settings", "set", "maxClipSizeMb", "1", "--json"],
    );
    let oversized = "x".repeat(1024 * 1024 + 1);
    for input in ["  \n", &oversized] {
        let output = run_with_stdin(&database, &["copy", "--json"], input);
        assert!(!output.status.success());
    }
    assert_eq!(
        success_json(&database, &["list", "--json"]),
        serde_json::json!([])
    );
    clean_database(&database);
}
