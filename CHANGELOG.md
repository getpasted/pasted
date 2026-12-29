# Changelog

Notable user-facing changes to Pasted are recorded here. The project follows semantic versioning after the stable `1.0.0` release.

## Unreleased

## 1.5.0 (2026-12-29)

- added on-device `meaning:` search for recent clips in Search, the HUD, and the CLI on macOS 14 or later with the local English contextual model
- added **Share with agent…** to review and save selected clips or a Bin’s direct members as plain text in a JSON file, plus `pasted agent export` and a Pasted skill to read the file
- fixed `pasted copy --json` and `pasted add --json` saving the output flag as clip text when reading from stdin
- updated zbus to 6.9.0 for Linux D-Bus connections to address [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html)
- updated Tauri, window-vibrancy, rpassword, and other Rust and frontend dependencies

## 1.4.0 (2026-12-26)

- added nested manual and Smart Bins with a Parent Bin picker and support for up to eight levels
- added live previews when dragging a branch to reorder or reparent it, remembered collapsed branches, and kept the original sidebar spacing for flat lists
- kept Clip assignments, rules, Transforms, hotkeys, protection, and concealment specific to each Bin, and moved children up one level when their parent is deleted
- included parent relationships and sibling order in Full Backup and History and Organization transfers, preserved custom order when importing older files, and kept same-named siblings distinct on reimport
- added an indented `pasted bin list`, `--parent-id` for creating and updating Bins, `--clear-parent` for moving a Bin to the top level, and `parent_id` and `sort_order` in JSON output
- refreshed frontend and Rust dependencies

## 1.3.0 (2026-12-16)

- applied the 1Password exclusion to its Safari toolbar popup when macOS Accessibility can detect it, while keeping ordinary Safari copies eligible for History
- skipped macOS clipboard entries marked concealed or transient, including 1Password's legacy confidential marker
- prevented copies made during a recording pause from entering History when recording resumes on macOS
- kept macOS app exclusions in effect through the first check after switching apps, which can also skip a new copy made immediately after switching
- refreshed frontend, Rust, and packaging dependencies

## 1.2.3 (2026-11-17)

- kept macOS menu bar icon clicks in the native tray menu instead of focusing the main window and dismissing the menu; and
- refreshed reviewed frontend, Rust, and Linux packaging dependencies.

## 1.2.2 — 2026-11-10

- made the selected Clipboard or Copycat tray icon appear immediately on Linux, including Omarchy, added high-contrast assets for light and dark panels, and exposed the icon-style control in Settings;
- preserved completed Welcome state across relaunches while keeping the explicit Settings action available to reopen it; and
- refreshed reviewed frontend, Rust, packaging, and CodeQL dependencies.

## 1.2.1 — 2026-10-02

- gave Smart Paste its own Functionality switch, independent of Transformations and Content Classification;
- stopped new detected-value analysis, hid its clip-detail panel and hotkey, and blocked GUI and CLI use while Smart Paste is off without deleting stored matches; and
- reviewed the time-limited Linux GLib advisory exception against the current Tauri dependency graph while upstream migration remains tracked in issue #15.

## 1.2.0 — 2026-09-25

- added Smart Paste, which selects a confidently matched value from copied text for the focused field, restores the original clipboard, and exposes the same detected-content contract in clip details and the CLI;
- added optional Apple Intelligence enrichment for detected paste values on supported Macs while keeping deterministic matching available without a model;
- prevented Smart Paste and other internal clipboard writes from returning to History, Queue, notifications, or capture automation;
- fixed History startup loading so the visible list fills reliably, including when saved-position restoration needs additional pages;
- preserved independent scroll positions across History, Bins, Clip Types, Content Types, Images, and other virtualized clip collections without revealing selected-clip actions before the selected row is visible;
- concealed pinned clip contents while the pinned roll-up is closed; and
- refreshed reviewed frontend and GitHub Actions dependencies.

## 1.1.0 — 2026-09-15

- unified Search around one focused modal from expanded or collapsed navigation, with immediate progress, filter helpers, layered Escape behavior, and restoration of the previous collection;
- made large History, Bin, type, and other collection views load in bounded pages without showing partially positioned or unstable lists;
- coordinated saved scroll restoration with collection reveal, using a bounded fallback for slow content, and cached recent collection pages for faster repeat navigation;
- bounded file-preview concurrency, latency, and memory use so missing external files cannot hold up an entire list;
- removed reordering affordances from Smart Bins while preserving manual ordering where it can be saved; and
- refreshed reviewed frontend, native, packaging, and CodeQL dependencies, including the current Rustls patch release.

## 1.0.2 — 2026-09-08

- added configurable automatic Snapshots when new clips arrive, with immediate creation, live countdown and list updates, restore, deletion, Full Backup export, and matching `pasted snapshots` commands;
- added fault-tolerant startup for moved or unavailable libraries, including verified Snapshot recovery, preservation of failed library files, and a clean default-library fallback with an informative Storage notice;
- reorganized Functionality controls around Storage, omitted disabled migration from welcome setup, and made Factory Reset remove automatic Snapshots while preserving manually exported Full Backups;
- changed the Snapshot defaults to one recovery point per day with the five newest Snapshots retained;
- fixed launch-at-login registration on macOS and kept capture notifications independent from main-window visibility;
- prevented wrapped welcome headings from overlapping their content;
- updated App Lock password hashing while preserving verification of existing saved credentials; and
- normalized Windows release notices before checksumming and refreshed reviewed frontend and native dependencies.

## 1.0.1 — 2026-09-01

- prevented virtualized History rows from appearing blank during long-list navigation;
- reduced translucent macOS window flicker and preserved window blur while App Lock opens and closes;
- polished the Copycat menu-bar icon and menu, removed the clipped HUD shadow, and standardized window terminology across every shipped locale; and
- refreshed reviewed build and frontend dependencies.

## 1.0.0 — 2026-08-27

Pasted 1.0 is the first stable release of the local, privacy-first clipboard manager for macOS, with preview builds for Linux and experimental unsigned builds for Windows.

- added searchable clipboard history for text, images, screenshots, PDFs, and copied files, with Bins, Smart Bins, pinning, protection, notes, Trash, revisions, Activity, and a persistent Copy Queue;
- added local Analysis with structural and media inspection, OCR, transcription, visual labels, editable Content Types and Classifiers, and explicit Smart Action suggestions;
- added deterministic and intelligence-assisted Transforms, including on-device Apple Intelligence on supported Macs and fail-closed structured-output validation across providers;
- added complete Full Backup and Restore, portable History and Organization transfer, external clipboard-manager imports, and safe database relocation;
- added shared GUI and CLI domain contracts, stable structured output, scoped Settings resets, and a bundled `pasted` command;
- added eight complete locales, RTL support, accessible themes, configurable feature gates, App Lock, private-browser exclusions, and bounded privacy-safe diagnostics;
- added signed, user-confirmed stable and prerelease updates; and
- added signed, notarized, stapled, and Gatekeeper-verified universal macOS distribution with checksums, dependency policy enforcement, third-party notices, and source plus platform artifact SPDX SBOMs.

See the complete [1.0 release notes](docs/RELEASE_NOTES_1.0.0.md).

## 1.0.0-rc.8 — 2026-08-27

This release candidate completes the signed-update acceptance experience before the stable release:

- moved release notes behind a concise `View changes…` control and rendered them as GitHub-flavored Markdown in a focused dialog;
- clarified the installation confirmation with signature-verification, mismatch-rejection, library-preservation, and restart expectations;
- added the initiating ellipsis to `Install and restart…` while keeping the final confirmation action immediate; and
- localized the complete update experience across every shipped locale and added a repeatable browser preview for acceptance testing.

## 1.0.0-rc.7 — 2026-08-27

This release candidate exercises the signed prerelease updater introduced in RC6 and tightens final release behavior:

- repaired cross-platform updater packaging, release-asset assembly, embedded signing configuration, and the mutable prerelease channel so RC6 can discover and install RC7 from immutable signed artifacts;
- combined the About version and update status control while preserving explicit, user-confirmed update checks;
- prevented startup clipboard snapshots and delayed post-capture processing from returning trashed clips to active History; and
- limited the Wayland App Exclusions note to Linux, gave Search History a distinct magnifying-glass icon, and clarified the Storage import action.

## 1.0.0-rc.6 — 2026-08-27

This release candidate establishes the first signed-update baseline and expands local intelligence:

- added Apple Intelligence as a first-class on-device Transform provider on supported Macs, with shared GUI and CLI availability, execution, fallback, timeout, cancellation, and privacy-safe error behavior;
- added provider-independent structured-output contracts using a bounded JSON Schema subset, rejecting unsupported schemas before execution and validating every provider response before it can be used;
- corrected the shipped Extractor schema contract and added cross-provider tests for objects, arrays, enums, bounds, patterns, nullability, required properties, and additional-property handling; and
- added signed, user-confirmed stable and prerelease update channels. RC6 is the manually installed baseline for the end-to-end RC6-to-later-candidate updater test required before stable 1.0.

## 1.0.0-rc.5 — 2026-08-26

This release candidate expands organization, recovery, local Analysis, and automation while hardening the shared contracts intended for 1.0:

- added multi-Bin organization with persistent per-Bin ordering, paste-by-ID clip hotkeys, explicit and inherited protection, and matching GUI, CLI, Activity, transfer, backup, Help, and localization behavior;
- added validated Full Backup and Full Restore for every durable Pasted-owned table plus interface state, including automatic pre-restore recovery snapshots;
- separated portable History and Organization transfer from Full Backup, added bounded preflight summaries, and added one-step restoration of every trashed clip;
- added seamless Activity loading, OpenTelemetry-shaped JSON archives, reporting CSV, safe deduplicating imports, and independent retention controls;
- bounded History, Trash, Search, and HUD queries with pagination, exact counts, incremental loading, and offscreen-card virtualization;
- unified Capture, Inspectors, Extractors, Classifiers, and Suggestions under one bounded Analysis lifecycle with shared GUI, CLI, and versioned privacy-safe JSON contracts;
- separated structural Clip Type, byte-verified File Format, semantic Content Type, and Source throughout Analysis, Insights, Search, Smart Bins, Functionality, Help, and documentation;
- added local Tesseract OCR, ffprobe and MediaInfo inspection, whisper.cpp transcription, and Apple Vision or cross-platform llama.cpp Visual Labels;
- made Visual Labels searchable and editable, preserved label edits in Clip Versions, and added shared minimum-confidence post-processing for shipped and custom label Extractors;
- unified shipped and custom Extractors under editable local recipes with guided setup, copyable commands, AI-assisted drafting and diagnosis, authoring history, reusable post-processing, and explicit expected no-output exit codes;
- made nonzero OCR status counts open Search for the matching clips and added stable clip-ID filtering to the GUI and CLI search contract;
- unified Search and Smart Bins around partial, case-insensitive Clip Type, Content Type, File Format, Source, and Visual Label matching with explicit operators and Functionality-aware behavior;
- added editable Content Types, Groups, and Classifiers with rescanning and safe migration of earlier classification preferences;
- made App Exclusions enforce independent text, image, file, and hotkey rules, and added private-browser capture exclusion for Safari, Chrome, Edge, Firefox, DuckDuckGo, and Brave;
- added confirmed, scoped Settings resets with exact change previews, shared defaults and validation, factory-reset coverage, and non-mutating `pasted settings reset <page> --dry-run --json` previews;
- added bounded external-history imports for Alfred, Pastebot, Pasta, Paste, CopyClip 2, Maccy, and Flycut;
- added welcome setup, reorganized Functionality settings, two new light themes, interactive capture previews, a global Notifications gate, and persistent workspace restoration;
- consolidated Transform storage and interfaces while refining manual editing, provider warnings, execution provenance, and deterministic GUI/CLI parity;
- normalized source metadata and stabilized screenshot, image-copy, file-reference, HUD, titlebar, and window-drag behavior; and
- added release-blocking license, advisory, mission-policy, dependency-review, notice, and source plus exact-artifact SPDX SBOM checks.

## 1.0.0-rc.4 — 2026-08-10

- renamed Backup settings to Storage and added a safe, reversible SQLite library-location workflow;
- added GUI and CLI controls to inspect, move, or restore the default library location;
- preserved source libraries as recovery copies and added bounded validation, rollback, and relocation tests; and
- introduced reusable, dismissible toast notifications for storage and backup feedback.

## 1.0.0-rc.3 — 2026-08-10

- restored the branded macOS DMG background and icon layout in CI-built releases; and
- added release verification that rejects DMGs missing their Finder presentation metadata.

## 1.0.0-rc.2 — 2026-08-09

This release candidate hardens the intended 1.0 build after RC1 testing:

- strengthened clipboard plain-text sanitization and bounded destructive-data paths;
- added rollback tests for factory reset, backup import, and cross-clip revision restoration;
- refreshed frontend, Rust, and GitHub Actions dependencies;
- added unsigned experimental Windows artifacts alongside the Linux preview;
- added the comprehensive GitHub Wiki and automated Wiki publishing; and
- completed repository security, contribution, support, conduct, and review policies.

## 1.0.0-rc.1 — 2026-08-08

The first public release candidate includes:

- local clipboard history for text, images, screenshots, PDFs, and file references;
- History search, Bins, Smart Bins, Queue, pinning, protection, notes, Trash, revisions, and activity logging;
- the HUD and configurable global hotkeys;
- deterministic and intelligence-assisted Transforms;
- native macOS OCR and bounded file previews;
- local backup, import, reset, feature gates, themes, diagnostics, and the bundled `pasted` CLI;
- a signed and notarized universal macOS DMG;
- experimental Linux x86_64 AppImage and Windows x86_64 packages.

See the complete [1.0 release notes](docs/RELEASE_NOTES_1.0.0.md).
