<!-- Modified by Nandu Krishnan, 2026-12-14, English localisation. -->
# Changes vs. Upstream (`sefga/dictor-tinyasr` v0.3.1)

This fork (`dictum`) is an English-localised build of [Dictor](https://github.com/sefga/dictor-tinyasr) v0.3.1 by Mikhail Sokolskii, renamed to **Dictum**.

## Summary of Changes

1. **Rename to Dictum & Updater Configuration**
   - Renamed the product and user-facing strings (window titles, tray tooltips, settings header, dialogs, error boxes, and Windows version resource) to **Dictum**.
   - Renamed the release binary from `dictor.exe` to `dictum.exe` (`Cargo.toml` `[[bin]]` and `assets/dictor.rc`).
   - Updated `REPO_URL` in `src/update/mod.rs` to `https://github.com/nanscity/dictum` and `current_asset_name()` on Windows to `dictum.exe` (with matching updates in `src/update/apply.rs` and `tests/update_smoke.rs`).

2. **English Localisation of UI, Strings, Comments, and Tests**
   - Translated all Russian UI labels, tray menus, settings panels, import dialogs, overlay status text, error messages, log messages, and code comments to English.
   - Added modification header comments (`Modified by Nandu Krishnan, 2026-12-14, English localisation.`) to every modified file.

3. **Documentation & Metadata**
   - `README.md`: Updated title to **Dictum**, added fork notice, upstream attribution, `GPL-3.0-or-later` licensing statement, source availability note, and non-endorsement disclaimer; translated documentation to English.
   - `CHANGELOG.md`: Translated release notes to English.
   - `Cargo.toml`: Retained `license = "GPL-3.0-or-later"` and upstream `repository = "https://github.com/sefga/dictor-tinyasr"`, added `homepage = "https://github.com/nanscity/dictum"`, and renamed `[[bin]]` to `dictum`.
   - `CHANGES.md`: Added this file documenting all changes relative to upstream.
   - `LICENSE`, `NOTICE`, and `THIRD_PARTY_LICENSES.md`: Retained unchanged from upstream.

## Modified Files

- `Cargo.toml`
- `README.md`
- `CHANGELOG.md`
- `build.rs`
- `scripts/fetch-models.ps1`
- `assets/dictor.rc`
- `assets/badges/download-macos.svg`
- `assets/badges/download-windows.svg`
- `assets/macos/Info.plist`
- `assets/macos/README-MACOS.txt`
- `src/main.rs`
- `src/app/coordinator.rs`
- `src/app/single_instance.rs`
- `src/asr/assets.rs`
- `src/asr/engine.rs`
- `src/asr/file.rs`
- `src/asr/formatting.rs`
- `src/asr/worker.rs`
- `src/audio/capture.rs`
- `src/audio/chime.rs`
- `src/audio/resample.rs`
- `src/clipboard/paste.rs`
- `src/hotkey/binding.rs`
- `src/hotkey/macos_tap.rs`
- `src/hotkey/state.rs`
- `src/hotkey/win32_hook.rs`
- `src/storage/autostart.rs`
- `src/storage/config.rs`
- `src/storage/draft.rs`
- `src/storage/history.rs`
- `src/storage/logger.rs`
- `src/storage/paths.rs`
- `src/storage/recordings.rs`
- `src/ui/icon.rs`
- `src/ui/theme.rs`
- `src/ui/macos/import.rs`
- `src/ui/macos/mod.rs`
- `src/ui/macos/overlay.rs`
- `src/ui/macos/settings.rs`
- `src/ui/macos/tray.rs`
- `src/ui/macos/widgets.rs`
- `src/ui/windows/canvas.rs`
- `src/ui/windows/import.rs`
- `src/ui/windows/mod.rs`
- `src/ui/windows/overlay.rs`
- `src/ui/windows/settings.rs`
- `src/ui/windows/tray.rs`
- `src/update/apply.rs`
- `src/update/mod.rs`
- `src/update/transport.rs`
- `tests/asr_smoke.rs`
- `tests/update_smoke.rs`

## Added Files

- `CHANGES.md`
