<!-- Modified by Nandu Krishnan, 2026-12-14, English localisation. -->
# Changelog

## [0.3.1] - 2026-12-11

### Added & Improved
- **Full macOS UI visual parity with Windows (`src/ui/macos/`, [spec.md](specs/008-macos-ui-parity/spec.md)):**
  - Replaced standard AppKit buttons and selectors with custom vector components (`DictorButtonView`, `DictorSelectorView` + native `NSMenu`, `DictorBadgeView`, `DictorTextBoxBgView`, `DictorDropZoneView`) using the unified mint-emerald palette and icons from `src/ui/theme.rs`.
  - Added live light/dark theme switching via `viewDidChangeEffectiveAppearance` and forced foreground focus for Settings and Import windows (`orderFrontRegardless` + `activate`).
- **Persistent `Dictor.app` code signing in CI/releases (`.github/workflows/ci.yml`, `release.yml`, `scripts/ci-macos-signing.sh`, `scripts/build-macos-app.sh`):**
  - Added optional `.p12` certificate import from GitHub Secrets (`MACOS_CERT_P12`, `MACOS_CERT_PASSWORD`, `MACOS_SIGN_IDENTITY`) into a temporary keychain with safe fallback to `ad-hoc` signing when secrets are absent.
  - Automatic synchronization of `CFBundleShortVersionString` in `Info.plist` from `Cargo.toml` during bundle builds and setup instructions in [README.md](README.md).

### Fixed
- **Reliable floating dictation capsule z-order on Windows (`src/ui/windows/overlay.rs`, `src/app/coordinator.rs`):** restores `SetWindowPos` (`HWND_TOPMOST` + `SWP_NOACTIVATE`) on show and periodically while visible so browsers (including Chrome) do not cover the capsule without stealing keyboard focus.
- Rebuilt portable Windows binary `dist/dictor.exe` for version `0.3.1`.

## [0.3.0] - 2026-12-08

### Added
- **One-click updater (Windows and macOS)** without an installer or new external Cargo crates (`src/update/`, [spec.md](specs/006-one-click-updater/spec.md)):
  - Quiet read-only check for the latest stable `vX.Y.Z` release via GitHub Releases redirect (on startup and every 24 hours, with a toggle in Settings and zero background requests when disabled).
  - Update badge and quick-update item in the Windows tray (`TrayController` + one-time `NIF_INFO`) and macOS menu bar (`NSStatusItem`), plus version status, download progress, "Update" button, and "What's new" link in Settings.
  - Native transport (`WinHTTP` + `BCrypt` on Windows, `curl` + `shasum` + `ditto` on macOS) with strict `SHA256SUMS.txt` verification.
  - Deferred restart until active dictation or audio import finishes, in-place swap via self-trampoline (`--apply-update` / `--cleanup-update`) preserving custom filename and `.bak` rollback on failure, UAC / Downloads fallback (Windows), and `/Applications` install prompt + stale Accessibility TCC reset on macOS.
- Dynamic latest-release links and badges in [README.md](README.md).
- Rebuilt portable Windows binary `dist/dictor.exe` for version `0.3.0`.

## [0.2.0] - 2026-12-06

### Added
- Native **Dictor** port for **macOS (Apple Silicon / `aarch64-apple-darwin`)** in pure Rust + AppKit (`objc2`), `CGEventTap`, `CoreAudio` (`cpal`), and `NSPasteboard` (PR #1 by `dumatel42`).
- Concurrent live dictation and offline audio file transcription on two separate ASR threads (`tinyasr-dictation` and background `tinyasr-import` sharing `Arc<Models>`) for **Windows** and **macOS**.
- Automated builds and release publishing for **Windows x64** (`dictor.exe`) and **macOS Apple Silicon** (`Dictor-macos-arm64.dmg`, `Dictor-macos-arm64.zip`) via GitHub Actions (`.github/workflows/ci.yml`, `.github/workflows/release.yml`) and `--package` option in `scripts/build-macos-app.sh`.

### Fixed
- Restored strict whitelist of portable clipboard formats when snapshotting the Windows clipboard (`src/clipboard/paste.rs`).
- Added immediate `AsrUiEvent::FileFinished(Err(...))` emission and `import_busy` reset when sending a command to the import thread fails (`src/asr/worker.rs`).
- Expanded concurrency test in `tests/asr_smoke.rs` to cover both start orders (dictation during import and import during open dictation).
- Rebuilt and updated portable Windows binary `dist/dictor.exe` for version `0.2.0`.

## [0.1.0] - 2026-12-03

### Added
- First public release of **Dictor** for Windows 10/11 x64 (`dictor.exe`, `tinyasr` Zipformer2 `en-ru-uk`, Silero VAD, WASAPI, Direct2D overlay, draft recovery, and offline audio file import).
