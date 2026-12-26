//! On-demand ranking of a bounded window. No vectors are persisted.
use super::super::{ClipSearchResult, DbState};
use super::parser::ParsedClipSearch;
use rusqlite::{Connection, Error, Result, ToSql};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(test)]
mod tests;

const CANDIDATES: usize = 128;
const RESULTS: usize = 10;
const TEXT_CHARS: usize = 256;
const UNAVAILABLE: &str =
    "Search by meaning requires the local English contextual model on macOS 14 or later";

pub(super) type Ranker = fn(&str, &[&str]) -> Result<Vec<f64>>;

pub(super) struct Page {
    pub limit: usize,
    pub offset: usize,
    pub bounded: bool,
}

pub(super) fn query_text(query: &str) -> Option<&str> {
    let query = query.trim_start();
    let prefix = "meaning:";
    query
        .get(..prefix.len())?
        .eq_ignore_ascii_case(prefix)
        .then(|| query[prefix.len()..].trim())
}

pub(super) fn score(query: &str, documents: &[&str]) -> Result<Vec<f64>> {
    #[cfg(target_os = "macos")]
    if let Some(scores) = macos::scores(query, documents) {
        return Ok(scores);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = (query, documents);
    Err(Error::InvalidParameterName(UNAVAILABLE.into()))
}

impl DbState {
    pub fn semantic_search_available() -> bool {
        #[cfg(target_os = "macos")]
        {
            macos::available()
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    }
}

#[derive(PartialEq)]
struct Candidate {
    id: i64,
    text: String,
}

fn candidates(
    conn: &Connection,
    filters: &str,
    parameters: &[Box<dyn ToSql>],
) -> Result<Vec<Candidate>> {
    // Never embed file paths. Only use an extraction bound to the current content.
    let sql = format!(
        "SELECT clips.id, SUBSTR(CASE WHEN clips.content_type = 'text'
              THEN clips.text_content ELSE extracted.searchable_text END, 1, {TEXT_CHARS}) AS excerpt
         FROM clips
         JOIN effective_clip_concealment AS privacy ON privacy.clip_id = clips.id
         LEFT JOIN clip_searchable_text AS extracted
           ON extracted.clip_id = clips.id AND extracted.input_hash = clips.content_hash
         WHERE {filters} AND privacy.is_concealed = 0 AND TRIM(excerpt) <> ''
         ORDER BY clips.created_at DESC, clips.id DESC LIMIT {CANDIDATES}"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(
        rusqlite::params_from_iter(parameters.iter().map(Box::as_ref)),
        |row| {
            Ok(Candidate {
                id: row.get(0)?,
                text: row.get(1)?,
            })
        },
    )?;
    rows.collect()
}

pub(super) fn search(
    db: &DbState,
    parsed: &ParsedClipSearch,
    filters: &str,
    parameters: &[Box<dyn ToSql>],
    page: Page,
    rank: Ranker,
) -> Result<ClipSearchResult> {
    let query = parsed.terms.join(" ");
    if parsed.requires_trashed || query.is_empty() || query.chars().count() > 512 {
        return Err(Error::InvalidParameterName(
            "Use meaning: with a phrase of up to 512 characters outside Trash".into(),
        ));
    }

    let window = candidates(&db.conn.lock(), filters, parameters)?;
    // Embedding may take time. Release the database mutex before calling the model.
    let texts = window
        .iter()
        .map(|candidate| candidate.text.as_str())
        .collect::<Vec<_>>();
    let scores = rank(&query, &texts)?;
    if scores.len() != window.len() || scores.iter().any(|score| !score.is_finite()) {
        return Err(Error::InvalidParameterName(UNAVAILABLE.into()));
    }
    let literal = query.to_lowercase();
    let mut ranked = window
        .into_iter()
        .zip(scores)
        .map(|(candidate, score)| {
            let exact = candidate.text.to_lowercase().contains(&literal);
            (candidate, exact, score)
        })
        .collect::<Vec<_>>();
    // Preserve newest-first ordering for ties and give literal phrases priority.
    ranked.sort_by(|(_, left, a), (_, right, b)| right.cmp(left).then_with(|| b.total_cmp(a)));

    let mut conn = db.conn.lock();
    let tx = conn.transaction()?;
    // A clip could have changed, moved to Trash or become concealed during ranking.
    let current = candidates(&tx, filters, parameters)?;
    let ids = ranked
        .into_iter()
        .filter(|(candidate, ..)| current.contains(candidate))
        .take(RESULTS)
        .map(|(candidate, ..)| candidate.id)
        .collect::<Vec<_>>();
    let total_count = ids.len();
    let ids = ids
        .into_iter()
        .skip(page.offset)
        .take(page.limit)
        .collect::<Vec<_>>();
    let mut items = if page.bounded {
        DbState::get_clip_list_items_by_ids_internal(&tx, &ids)?
    } else {
        DbState::get_clips_by_ids_internal(&tx, &ids)?
    };
    for item in &mut items {
        item.html_content = None;
        item.image_base64 = None;
    }
    Ok(ClipSearchResult {
        schema_version: 1,
        items,
        total_count,
        limit: page.limit,
        offset: page.offset,
    })
}
