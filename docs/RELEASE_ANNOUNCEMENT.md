Keep the link. Skip the login.

Pasted 1.3.0 brings the 1Password exclusion to the Safari toolbar popup on Mac. Leave 1Password in **Settings → App Exclusions** and give Pasted Accessibility access. When Pasted detects the popup, it applies your 1Password rules. Ordinary Safari copies still follow your Safari settings.

Pasted also skips copies marked concealed or transient on macOS. A copy made while recording is paused stays out of History when recording resumes.

Popup detection has limits. A hidden toolbar button, a popup that closes between checks, or a delayed copy can slip through. Use Autofill or pause recording before copying sensitive information. The first check after leaving an excluded app still honors its rules, so a copy made immediately after switching can be skipped.

The primary build is a signed, notarized, and stapled universal app for macOS 13 or newer, on Apple Silicon and Intel.

**[Download Pasted 1.3.0](https://github.com/getpasted/pasted/releases/tag/v1.3.0)**

[Read the full changelog](https://github.com/getpasted/pasted/blob/v1.3.0/CHANGELOG.md)

Update from **Settings → About** or use Homebrew.

```sh
brew upgrade --cask getpasted/tap/pasted
```

Linux x86_64 has an AppImage preview. Windows x86_64 has experimental unsigned builds. Every release includes checksums, updater signatures, third-party notices, and source plus exact-artifact SBOMs.

Tell us what happened in [Discussions](https://github.com/getpasted/pasted/discussions). File reproducible bugs in [Issues](https://github.com/getpasted/pasted/issues). Please leave private clipboard contents and credentials out of reports.

Copy irresponsibly.

<!-- pasted-release:v1.3.0 -->
