use super::super::*;
use super::parse_clip_search;
use super::parser::ParsedClipSearch;

pub(super) fn validate(request: &ClipSearchRequest) -> Result<()> {
    if request.query.len() > MAX_CLIP_SEARCH_QUERY_BYTES {
        return Err(rusqlite::Error::InvalidParameterName(
            "Search query exceeds its safety limit".into(),
        ));
    }
    if request.offset > MAX_CLIP_SEARCH_OFFSET {
        return Err(rusqlite::Error::InvalidParameterName(
            "Search offset exceeds its safety limit".into(),
        ));
    }
    if request.limit > MAX_CLIP_SEARCH_PAGE_SIZE {
        return Err(rusqlite::Error::InvalidParameterName(format!(
            "Search limit must not exceed {MAX_CLIP_SEARCH_PAGE_SIZE}"
        )));
    }
    if request.clip_ids.len() > MAX_CLIP_SEARCH_IDS || request.clip_ids.iter().any(|id| *id <= 0) {
        return Err(rusqlite::Error::InvalidParameterName(
            "Clip ID filters exceed their safety limit or contain an invalid ID".into(),
        ));
    }
    let requested_filter_count = request.clip_types.len()
        + request.content_types.len()
        + request.file_formats.len()
        + request.sources.len();
    if requested_filter_count > MAX_CLIP_SEARCH_FILTERS {
        return Err(rusqlite::Error::InvalidParameterName(
            "Search filters exceed their safety limit".into(),
        ));
    }
    let validate_filter =
        |value: &String| !value.trim().is_empty() && value.len() <= 256 && !value.contains('\0');
    if request
        .clip_types
        .iter()
        .chain(&request.content_types)
        .chain(&request.file_formats)
        .chain(&request.sources)
        .any(|value| !validate_filter(value))
    {
        return Err(rusqlite::Error::InvalidParameterName(
            "Search filter is empty or exceeds its safety limit".into(),
        ));
    }
    Ok(())
}

pub(super) fn parse(request: &ClipSearchRequest) -> Result<ParsedClipSearch> {
    let mut parsed = parse_clip_search(&request.query);
    parsed.clip_ids.extend(request.clip_ids.iter().copied());
    parsed.clip_ids.sort_unstable();
    parsed.clip_ids.dedup();
    parsed.clip_types.extend(
        request
            .clip_types
            .iter()
            .map(|value| value.trim().to_lowercase()),
    );
    parsed.content_types.extend(
        request
            .content_types
            .iter()
            .map(|value| value.trim().to_lowercase()),
    );
    parsed.file_formats.extend(
        request
            .file_formats
            .iter()
            .map(|value| value.trim().to_lowercase()),
    );
    parsed.sources.extend(
        request
            .sources
            .iter()
            .map(|value| value.trim().to_lowercase()),
    );
    parsed.requires_trashed |= request.trash;
    let parsed_filter_count = parsed.clip_types.len()
        + parsed.content_types.len()
        + parsed.file_formats.len()
        + parsed.sources.len();
    if parsed_filter_count > MAX_CLIP_SEARCH_FILTERS
        || parsed.clip_ids.len() > MAX_CLIP_SEARCH_IDS
        || parsed.terms.len() > MAX_CLIP_SEARCH_TERMS
        || (!parsed.semantic && parsed.terms.iter().any(|term| term.len() > 256))
        || parsed
            .clip_types
            .iter()
            .chain(&parsed.content_types)
            .chain(&parsed.file_formats)
            .chain(&parsed.sources)
            .any(|value| value.len() > 256 || value.contains('\0'))
    {
        return Err(rusqlite::Error::InvalidParameterName(
            "Search terms or filters exceed their safety limit".into(),
        ));
    }

    Ok(parsed)
}
