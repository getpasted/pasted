use super::*;
use crate::db::{tests::setup_test_db, ClipSearchRequest};

fn request(query: &str) -> ClipSearchRequest {
    ClipSearchRequest {
        query: query.to_string(),
        ..Default::default()
    }
}

fn never_rank(_: &str, _: &[&str]) -> Result<Vec<f64>> {
    panic!("should not invoke a model")
}

#[test]
fn meaning_is_opt_in_and_preserves_ordinary_search() {
    let db = setup_test_db();
    db.save_text_clip("plain meaning:word", "Editor").unwrap();
    assert_eq!(
        db.search_clips_with_projection(&request("word"), false, never_rank)
            .unwrap()
            .total_count,
        1
    );
    assert_eq!(
        db.search_clips_with_projection(&request("regex:meaning:word"), false, never_rank)
            .unwrap()
            .total_count,
        1
    );
    for query in [
        "meaning:",
        "meaning: is:trashed hello",
        "meaning: source:Editor",
    ] {
        assert!(db
            .search_clips_with_projection(&request(query), false, never_rank)
            .is_err());
    }
    db.save_setting("enableSources", "false").unwrap();
    assert_eq!(
        db.search_clips_with_projection(&request("meaning:hello source:Editor"), false, never_rank)
            .unwrap()
            .total_count,
        0
    );
}

#[test]
fn disabling_search_blocks_ranking_but_preserves_internal_queries() {
    let db = setup_test_db();
    db.save_setting("enableSearch", "false").unwrap();
    let error = db
        .search_clips_with_projection(&request("meaning:delivery"), false, never_rank)
        .unwrap_err();
    assert!(error.to_string().contains("Clip Search is disabled"));
    db.search_clips_with_projection(&request("delivery"), false, never_rank)
        .unwrap();
}

#[test]
fn filter_before_ranking_and_paginate_after_ranking() {
    let db = setup_test_db();
    let best = db.save_text_clip("a parcel", "Mail").unwrap();
    let other = db.save_text_clip("a letter", "Mail").unwrap();
    let hidden = db.save_text_clip("hidden", "Mail").unwrap();
    db.toggle_concealed(hidden.id).unwrap();
    let deleted = db.save_text_clip("trashed", "Mail").unwrap();
    db.delete_clip(deleted.id).unwrap();
    db.save_text_clip("outside", "Browser").unwrap();
    let mut query = request("MEANING:where is my package source:mail");
    query.limit = 1;
    fn mock(q: &str, texts: &[&str]) -> Result<Vec<f64>> {
        assert_eq!(q, "where is my package");
        assert_eq!(texts, ["a letter", "a parcel"]);
        Ok(vec![0.1, 0.9])
    }
    for bounded in [true, false] {
        for (offset, id) in [(0, best.id), (1, other.id)] {
            query.offset = offset;
            let result = db
                .search_clips_with_projection(&query, bounded, mock)
                .unwrap();
            assert_eq!(result.total_count, 2);
            assert_eq!(result.items.len(), 1);
            assert_eq!(result.items[0].id, id);
        }
    }
}

#[test]
fn rank_only_current_extracted_text_and_never_return_it() {
    let db = setup_test_db();
    let file = db
        .save_clip(
            "file",
            Some(r#"["/tmp/interview.wav"]"#),
            None,
            None,
            "file-hash",
            "Tests",
        )
        .unwrap();
    let extractor = db
        .get_content_extractors()
        .unwrap()
        .into_iter()
        .find(|e| e.stable_ref == crate::content_extraction::WHISPER_TRANSCRIPTION_REF)
        .unwrap();
    db.replace_clip_searchable_text(
        file.id,
        &file.content_hash,
        &extractor,
        Some("interview transcript"),
    )
    .unwrap();
    let query = request("meaning:conversation");
    let result = db
        .search_clips_with_projection(&query, false, |_, texts| {
            assert_eq!(texts, ["interview transcript"]);
            Ok(vec![0.9])
        })
        .unwrap();
    assert_eq!(result.items[0].id, file.id);
    assert!(!serde_json::to_string(&result)
        .unwrap()
        .contains("interview transcript"));
    db.conn
        .lock()
        .execute("UPDATE clip_searchable_text SET input_hash='stale'", [])
        .unwrap();
    let result = db
        .search_clips_with_projection(&query, false, |_, texts| {
            assert!(texts.is_empty());
            Ok(vec![])
        })
        .unwrap();
    assert_eq!(result.total_count, 0);
}

#[test]
fn bound_input_rank_literal_matches_first_and_reject_invalid_scores() {
    let db = setup_test_db();
    let first = db.save_text_clip("actual phrase", "Mail").unwrap();
    let long = db.save_text_clip(&"あ".repeat(700), "Mail").unwrap();
    let mut query = request("meaning:phrase");
    query.clip_ids = vec![first.id, long.id];
    let result = db
        .search_clips_with_projection(&query, false, |_, texts| {
            assert_eq!(texts[0].chars().count(), TEXT_CHARS);
            Ok(vec![1.0, 0.1])
        })
        .unwrap();
    assert_eq!(result.items[0].id, first.id);
    assert!(db
        .search_clips_with_projection(&query, false, |_, _| Ok(vec![]))
        .is_err());
    assert!(db
        .search_clips_with_projection(&query, false, |_, _| Ok(vec![f64::NAN, 0.0]))
        .is_err());
}

#[test]
fn missing_model_has_an_explicit_error() {
    if !DbState::semantic_search_available() {
        assert!(score("parcel", &["package"])
            .unwrap_err()
            .to_string()
            .contains("macOS"));
    }
}

#[test]
fn preserve_english_phrases_and_filter_values() {
    let plan = super::super::parse_clip_search("meaning:Where's my Mac? source:'Apple Mail'");
    assert!(plan.semantic);
    assert_eq!(plan.terms.join(" "), "Where's my Mac?");
    assert_eq!(plan.sources, ["apple mail"]);
}

#[test]
fn window_and_nearest_results_are_bounded_and_ties_are_stable() {
    let db = setup_test_db();
    let mut newest = 0;
    for i in 0..=CANDIDATES {
        newest = db
            .save_text_clip(&format!("delivery {i}"), "Mail")
            .unwrap()
            .id;
    }
    let result = db
        .search_clips_with_projection(&request("meaning:parcel"), true, |_, texts| {
            assert_eq!(texts.len(), CANDIDATES);
            assert!(!texts.contains(&"delivery 0"));
            Ok(vec![0.5; texts.len()])
        })
        .unwrap();
    assert_eq!(result.total_count, RESULTS);
    assert_eq!(result.items.len(), RESULTS);
    assert_eq!(result.items[0].id, newest);
}
