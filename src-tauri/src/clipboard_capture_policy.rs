use std::path::Path;
use std::time::{Duration, Instant};

use crate::db::DbState;

mod pasteboard;
pub(crate) use pasteboard::clipboard_change_marker;
use pasteboard::clipboard_has_skip_marker;

pub(crate) const FILE_IMAGE_STABILIZATION_ATTEMPTS: usize = 20;
pub(crate) const FILE_IMAGE_STABILIZATION_INTERVAL: Duration = Duration::from_millis(100);

const COMPOSITE_CAPTURE_WINDOW: Duration = Duration::from_secs(2);

pub(crate) struct RecentImageCapture {
    pub(crate) clip_id: i64,
    pub(crate) content_hash: String,
    captured_at: Instant,
}

impl RecentImageCapture {
    pub(crate) fn new(clip_id: i64, content_hash: String) -> Self {
        Self {
            clip_id,
            content_hash,
            captured_at: Instant::now(),
        }
    }

    pub(crate) fn is_current(&self) -> bool {
        self.captured_at.elapsed() <= COMPOSITE_CAPTURE_WINDOW
    }
}

pub(crate) fn configured_capture_bytes(db: &DbState) -> usize {
    let configured = db.get_setting("maxClipSizeMb").ok().flatten();
    capture_bytes_for_setting(configured.as_deref())
}

fn capture_bytes_for_setting(configured: Option<&str>) -> usize {
    crate::resource_limits::configured_clip_capture_bytes(configured)
}

pub(crate) fn is_image_file_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "avif"
                    | "bmp"
                    | "gif"
                    | "heic"
                    | "heif"
                    | "ico"
                    | "jpeg"
                    | "jpg"
                    | "png"
                    | "tif"
                    | "tiff"
                    | "webp"
            )
        })
}

fn is_file_manager_source(source: Option<&str>) -> bool {
    source.is_some_and(|source| {
        matches!(
            source.trim().to_ascii_lowercase().as_str(),
            "finder"
                | "file explorer"
                | "windows explorer"
                | "explorer"
                | "files"
                | "nautilus"
                | "dolphin"
                | "thunar"
                | "nemo"
                | "caja"
                | "pcmanfm"
        )
    })
}

pub(crate) fn inferred_screenshot_source(path: &Path) -> Option<&'static str> {
    let name = path.file_name()?.to_str()?.to_ascii_lowercase();
    if name.contains("cleanshot") {
        return Some("CleanShot X");
    }
    (name.starts_with("screenshot ") || name.starts_with("screen shot ")).then_some("Screenshot")
}

pub(crate) fn resolved_capture_source<'a>(
    active_app: Option<&'a str>,
    inferred_source: Option<&'a str>,
) -> Option<&'a str> {
    if inferred_source == Some("CleanShot X") {
        return inferred_source;
    }
    if is_file_manager_source(active_app) {
        active_app
    } else {
        inferred_source.or(active_app)
    }
}

pub(crate) fn composite_image_source(inferred_source: Option<&str>) -> &str {
    inferred_source.unwrap_or("Screenshot")
}

/// Resolve the common composite clipboard payload where one image file is
/// accompanied by bitmap bytes. Ordinary file-manager copies retain their file
/// identity; high-confidence screenshot and ambiguous producers prefer the bitmap
/// so previews, image paste, and OCR continue to work.
pub(crate) fn prefer_bitmap_for_image_file(
    bitmap_available: bool,
    active_app: Option<&str>,
    inferred_source: Option<&str>,
) -> bool {
    bitmap_available
        && (!is_file_manager_source(active_app) || inferred_source == Some("CleanShot X"))
}

pub(crate) fn is_pasted_source(source: Option<&str>) -> bool {
    source.is_some_and(|source| {
        matches!(
            source.trim().to_ascii_lowercase().as_str(),
            "pasted" | "pasted-app"
        )
    })
}

pub(crate) fn should_prefer_composite_image(
    image_file: bool,
    delayed_match: bool,
    bitmap_available: bool,
    active_app: Option<&str>,
    inferred_source: Option<&str>,
) -> bool {
    image_file
        && (delayed_match
            || prefer_bitmap_for_image_file(bitmap_available, active_app, inferred_source))
}

pub(crate) fn should_coalesce_recent_image(
    single_image_file: bool,
    file_matches_recent_image: bool,
    active_app: Option<&str>,
    inferred_source: Option<&str>,
    recent_image_is_current: bool,
) -> bool {
    single_image_file
        && (file_matches_recent_image || is_pasted_source(active_app) || inferred_source.is_some())
        && recent_image_is_current
}

pub(crate) fn already_processed_change(marker: Option<i64>, processed: Option<i64>) -> bool {
    marker.is_some() && marker == processed
}

pub(crate) fn should_skip_change(
    marker: Option<i64>,
    paused: bool,
    processed: &mut Option<i64>,
) -> bool {
    skip_change(marker, paused, processed, clipboard_has_skip_marker)
}

fn skip_change(
    marker: Option<i64>,
    paused: bool,
    processed: &mut Option<i64>,
    marked_private: impl FnOnce() -> bool,
) -> bool {
    if already_processed_change(marker, *processed) {
        return true;
    }
    if paused || marked_private() {
        // Consume skipped copies so that a focus change cannot replay them.
        *processed = marker.or(*processed);
        return true;
    }
    false
}

pub(crate) fn finish_change(marker: Option<i64>, processed: &mut Option<i64>) -> bool {
    // A producer can replace the clipboard during a read, particularly while
    // waiting for a screenshot. Re-evaluate a replacement on the next poll.
    let private = clipboard_has_skip_marker();
    accept_generation(marker, clipboard_change_marker(), private, processed)
}

fn accept_generation(
    start: Option<i64>,
    end: Option<i64>,
    private: bool,
    processed: &mut Option<i64>,
) -> bool {
    if start != end {
        return false;
    }
    *processed = start;
    !private
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paused_and_private_changes_cannot_be_replayed_after_focus_moves() {
        let mut processed = Some(10);
        assert!(skip_change(Some(11), true, &mut processed, || panic!()));
        assert!(skip_change(Some(11), false, &mut processed, || panic!()));
        assert!(skip_change(Some(12), false, &mut processed, || true));
        assert!(skip_change(Some(12), false, &mut processed, || panic!()));
        assert!(!skip_change(Some(13), false, &mut processed, || false));
        assert_eq!(processed, Some(12));
    }

    #[test]
    fn only_stable_unmarked_reads_are_accepted() {
        let mut processed = Some(10);
        assert!(!accept_generation(
            Some(11),
            Some(12),
            false,
            &mut processed
        ));
        assert_eq!(processed, Some(10));
        assert!(!accept_generation(Some(12), Some(12), true, &mut processed));
        assert_eq!(processed, Some(12));
        assert!(accept_generation(Some(13), Some(13), false, &mut processed));
        assert_eq!(processed, Some(13));
        assert!(accept_generation(None, None, false, &mut None));
    }

    #[test]
    fn screenshot_sources_override_ambiguous_producers() {
        assert_eq!(
            inferred_screenshot_source(Path::new("/Users/pasted/Desktop/CleanShot 2026-08-11.png")),
            Some("CleanShot X")
        );
        assert_eq!(
            inferred_screenshot_source(Path::new("Screenshot 2026-08-11.png")),
            Some("Screenshot")
        );
        assert_eq!(
            resolved_capture_source(Some("Finder"), Some("CleanShot X")),
            Some("CleanShot X")
        );
        assert_eq!(
            resolved_capture_source(Some("Finder"), None),
            Some("Finder")
        );
        assert_eq!(composite_image_source(None), "Screenshot");
    }

    #[test]
    fn image_file_preference_distinguishes_file_manager_and_screenshot_copies() {
        assert!(!should_prefer_composite_image(
            true,
            false,
            true,
            Some("Finder"),
            None
        ));
        assert!(should_prefer_composite_image(
            true,
            false,
            true,
            Some("Finder"),
            Some("CleanShot X")
        ));
        assert!(should_prefer_composite_image(
            true,
            true,
            false,
            Some("File Explorer"),
            None
        ));
        assert!(!should_prefer_composite_image(
            false, true, true, None, None
        ));
    }

    #[test]
    fn duplicate_and_recent_image_decisions_are_explicit() {
        assert!(!already_processed_change(Some(42), None));
        assert!(!already_processed_change(Some(43), Some(42)));
        assert!(already_processed_change(Some(42), Some(42)));
        assert!(!already_processed_change(None, None));

        assert!(should_coalesce_recent_image(
            true,
            true,
            Some("Preview"),
            None,
            true
        ));
        assert!(should_coalesce_recent_image(
            true,
            false,
            Some("Pasted"),
            None,
            true
        ));
        assert!(!should_coalesce_recent_image(
            true,
            true,
            Some("Preview"),
            None,
            false
        ));
        assert!(!should_coalesce_recent_image(false, true, None, None, true));
    }

    #[test]
    fn configured_capture_size_uses_the_shared_bounded_policy() {
        assert_eq!(capture_bytes_for_setting(Some("25")), 25 * 1024 * 1024);
        assert_eq!(
            capture_bytes_for_setting(Some("not-a-number")),
            capture_bytes_for_setting(None)
        );
        assert_eq!(
            capture_bytes_for_setting(Some("999999")),
            crate::resource_limits::MAX_CLIP_TEXT_BYTES
        );
    }
}
