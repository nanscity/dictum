<!-- Modified by Nandu Krishnan, 2026-12-14, English localisation. -->
# Dictum

This is an English-localised fork of [Dictor](https://github.com/sefga/dictor-tinyasr) by Mikhail Sokolskii, with the interface translated to English. It is licensed under `GPL-3.0-or-later`; the full source code for every build is available in this repository and attached to each release. It is completely free, is not sold anywhere, and is not endorsed by the upstream author.

[![Rust](https://img.shields.io/badge/Made%20with-Rust-orange.svg)](#)
[![Engine: tinyasr](https://img.shields.io/badge/Model-tinyasr%20(Zipformer2%20en--ru--uk)-blue.svg)](#model--tech-stack)
[![VAD: Silero VAD](https://img.shields.io/badge/VAD-Silero%20VAD-green.svg)](#model--tech-stack)
[![Platform: Windows x64 | macOS](https://img.shields.io/badge/Platform-Windows%20x64%20%7C%20macOS%20Apple%20Silicon-0078D6.svg)](#download--run)
[![Latest Release](https://img.shields.io/github/v/release/sefga/dictor-tinyasr?label=Release&color=2563EB)](https://github.com/sefga/dictor-tinyasr/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-brightgreen.svg)](LICENSE)

**Dictor** is a pure **Rust** desktop application for **Windows 10/11 x64** and **macOS (Apple Silicon)** that turns microphone speech into text in any window (ChatGPT, Obsidian, Codex, Telegram, editors, terminals) via a global hotkey and transcribes audio files **completely offline**—with no Python, Electron, FFmpeg, local servers, or GPU required (**0 GB VRAM**).

Inside a single binary (~37 MiB: portable [dictor.exe](dist/dictor.exe) on Windows or native `Dictor.app` bundle on macOS) are embedded **[tinyasr](https://github.com/dkaraush/tinyasr) (`en-ru-uk`, Zipformer2)** weights with built-in punctuation and capitalization, plus **Silero VAD**.

<p align="center">
  <a href="https://github.com/sefga/dictor-tinyasr/releases/latest/download/dictor.exe"><img src="assets/badges/download-windows.svg" alt="Download for Windows — dictor.exe (x64)" height="68" /></a>
  &nbsp;&nbsp;
  <a href="https://github.com/sefga/dictor-tinyasr/releases/latest/download/Dictor-macos-arm64.dmg"><img src="assets/badges/download-macos.svg" alt="Download for Mac — Dictor-macos-arm64.dmg (Apple Silicon)" height="68" /></a>
  <br />
  <sub>
    Latest release: <a href="https://github.com/sefga/dictor-tinyasr/releases/latest"><img src="https://img.shields.io/github/v/release/sefga/dictor-tinyasr?display_name=tag&amp;label=latest&amp;color=2563EB" alt="Latest release" valign="middle" /></a> ·
    Mac (ZIP archive): <a href="https://github.com/sefga/dictor-tinyasr/releases/latest/download/Dictor-macos-arm64.zip"><code>Dictor-macos-arm64.zip</code></a> ·
    Windows in repo: <a href="dist/dictor.exe"><code>dist/dictor.exe</code></a> ·
    <a href="https://github.com/sefga/dictor-tinyasr/releases/latest/download/SHA256SUMS.txt"><code>SHA256SUMS.txt</code></a>
  </sub>
</p>

---

## Download & Run

- **Windows 10/11 x64 (1-click):** [`dictor.exe` (GitHub Releases)](https://github.com/sefga/dictor-tinyasr/releases/latest/download/dictor.exe) · repo mirror: [`dist/dictor.exe`](dist/dictor.exe)
- **macOS Apple Silicon (1-click):** [`Dictor-macos-arm64.dmg`](https://github.com/sefga/dictor-tinyasr/releases/latest/download/Dictor-macos-arm64.dmg) or [`Dictor-macos-arm64.zip`](https://github.com/sefga/dictor-tinyasr/releases/latest/download/Dictor-macos-arm64.zip) *(`Dictor.app`; can also be built in one command from source — see [Building from Source](#building-from-source))*
- **All release assets & checksums:** [GitHub Releases (`latest`)](https://github.com/sefga/dictor-tinyasr/releases/latest) · [`SHA256SUMS.txt`](https://github.com/sefga/dictor-tinyasr/releases/latest/download/SHA256SUMS.txt) *(includes `LICENSE`, `NOTICE`, `THIRD_PARTY_LICENSES.md`, and source code)*

**Running after download:**
- **Windows:** no installation required — download `dictor.exe` and run it (settings and data are stored in `%APPDATA%\TinyASR Desktop`).
- **macOS:** open the `.dmg` and drag `Dictor.app` to **Applications** (`/Applications`). Because the release bundle is ad-hoc signed without paid Apple notarization, Gatekeeper blocks browser-downloaded launches on first run *(macOS 15 Sequoia+ removed the old Right-Click → Open workaround)*. Open it using either method (instructions are also inside the `.dmg`):
  1. **Via System Settings (no Terminal):** try opening `Dictor.app` from Applications → click **Done / OK** → go to **System Settings → Privacy & Security** → scroll down and click **Open Anyway**.
  2. **Via Terminal (1 command):** open **Terminal** and clear the browser quarantine attribute:
     ```bash
     xattr -dr com.apple.quarantine /Applications/Dictor.app
     ```
  After launching, grant **Microphone** and **Accessibility** permissions. Data is stored in `~/Library/Application Support/TinyASR Desktop`.

No config files or databases are created next to the executable. The application data directory stores user settings, the last 10 phrases history, backup WAV recordings, and a technical log (strictly without speech text).

---

## Model & Tech Stack

| Component | Technology / Model | Details |
| :--- | :--- | :--- |
| **Language & UI** | **Rust** + Win32 / Direct2D (Windows) · AppKit via `objc2` (macOS) | Pure native code, no Electron, Node.js, Python, or external dynamic libraries |
| **ASR Engine** | **[`tinyasr`](https://github.com/dkaraush/tinyasr)** (`vendor/tinyasr/`, commit `074a3276`) | Pure Rust, zero dependencies, SIMD CPU acceleration, streaming + 2-pass `beam = 4` |
| **Acoustic Model** | **`en-ru-uk`** (`Zipformer2`, 63M params, `int4`) | ~31.9 MiB gzip; built-in punctuation and capitalization; trained on YODAS v3 (`CC BY 3.0`) |
| **Voice Activity (VAD)** | **Silero VAD** (`silero_vad.onnx.gz`) | Automatic silence trimming and utterance boundary detection |
| **Audio Capture** | **WASAPI** (`cpal`) + **MMCSS `"Audio"`** (Windows) · **CoreAudio** (`cpal`) (macOS) | Dedicated 16 kHz preprocessing thread and non-blocking callback |
| **File Decoders** | **Symphonia** + **`symphonia-opus`** | Pure Rust without external FFmpeg |

---

## Optimization for Weak / Low-End CPUs

1. **Auto CPU profile (`AsrCpuProfile`):** decoder threads are computed as `(logical_cores - 1).clamp(1, 4)` — at least one core always remains free for the OS and audio capture. On CPUs with `<= 4` logical cores, `low_cpu = true` is enabled automatically (less frequent intermediate passes during dictation, while final text still runs full `beam = 4`).
2. **Zero load on WASAPI callback:** the audio callback runs under MMCSS `"Audio"` priority with no allocations or resampling, pushing raw packets into a fixed pool of 512 buffers (`PACKETS = 512`).
3. **Resilient to `buffer underrun/overrun` (`Xrun`):** `ErrorKind::Xrun` events do not abort dictation and are tracked in diagnostics without losing already-spoken phrases.
4. **Language selection:** defaults to `English (EN)` (with `Auto (EN + RU)` and `Russian (RU)` selectable in Settings), reducing decoder overhead when dictating in a single language.

---

## Features & Data Safety

- **Hybrid hotkey (`Ctrl + Win` on Windows, `Option + Command` (`⌥ + ⌘`) on macOS by default):**
  - **Hold** — Push-to-Talk;
  - **Short tap** — hands-free mode (with automatic finalization at 15 minutes);
  - **`Esc`** — cancel dictation;
  - Suppresses accidental Start menu opening on Windows and captures global shortcuts via `CGEventTap` on macOS.
- **Non-activating floating mini-panel (`WS_EX_NOACTIVATE` / `NSWindowStyleMaskNonactivatingPanel`):** displays microphone level and live text above the active application without stealing focus.
- **Safe paste (`Ctrl+V` / `Cmd+V`):** layout-independent, with full snapshot and restore of portable clipboard formats (text, screenshots/images, files, HTML/RTF) and `org.nspasteboard.TransientType` on macOS.
- **Long-speech protection & crash recovery:**
  - Parallel 16 kHz WAV recording (`Recordings/` in the app data folder) with periodic header checkpoints — if a microphone drops or crashes, you can finish transcribing via *"Transcribe last unfinished recording"*;
  - Automatic recovery of unfinished `draft.json` on startup;
  - Compact rotating technical log `app.log` (never logs recognized speech or audio).
- **Offline audio file transcription (concurrent with dictation):** open *"Transcribe audio…"* in Settings or *"Transcribe audio file…"* in the tray, drag a file into the window (or browse from disk). Supports **MP3, Opus, M4A (AAC-LC & ALAC), WAV, FLAC, AAC, Ogg Vorbis, AIFF, CAF**, plus compatible audio tracks in **MP4, WebM, and MKV**. *(AMR, WMA, and proprietary voice-recorder formats are not supported.)* File transcription runs on a separate background ASR thread (`tinyasr-import` at reduced CPU priority) sharing `Arc<Models>` and **does not block live dictation** (`tinyasr-dictation`). The source file is opened read-only; results can be copied or saved as UTF-8 `.txt`.
- **One-click updater (no installer):** quiet read-only check for stable GitHub releases every 24 hours (can be disabled in Settings, zero telemetry), `SHA256SUMS.txt` verification, waits for active dictation/import to finish, and atomically swaps `dictor.exe` or `Dictor.app` while preserving filename, settings, and `.bak` rollback.

---

## Building from Source

The repository already includes `vendor/tinyasr` sources and compressed model weights in `assets/models/`. Platform-specific code is gated with `#[cfg(target_os = ...)]`:

| Layer | Shared Core | Windows (`x64`) | macOS (`Apple Silicon`) |
| :--- | :--- | :--- | :--- |
| **UI** | `src/ui/icon.rs`, `src/ui/mod.rs` | `src/ui/windows/` | `src/ui/macos/` |
| **Hotkeys** | `src/hotkey/state.rs`, `binding.rs` | `src/hotkey/win32_hook.rs` | `src/hotkey/macos_tap.rs` |
| **OS Adapters** | `src/asr/`, `src/audio/`, `src/storage/`, `src/app/` | Win32 branches in `clipboard/paste.rs`, `single_instance.rs`, `autostart.rs` | AppKit/CGEvent branches in `clipboard/paste.rs`, `single_instance.rs`, `autostart.rs` |
| **Resources & Build** | `Cargo.toml`, `build.rs` | `assets/dictor.*`, `assets/app.manifest`, `.cargo/config.toml` | `assets/macos/`, `scripts/build-macos-app.sh` |

### Windows 10/11 x64

Requires **Rust (MSVC toolchain)** and **Visual Studio Build Tools** with **Windows SDK**. With a populated Cargo cache, builds work completely offline:

```powershell
cargo check --all-targets --locked --offline
cargo clippy --no-deps --all-targets --locked --offline -- -D warnings
cargo test --release --locked --offline
cargo build --release --locked --offline
```

Output binary: `target\release\dictor.exe` *(if you need to re-fetch model weights from upstream `tinyasr`, run `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\fetch-models.ps1`)*.

### macOS (Apple Silicon)

Requires **Xcode Command Line Tools** and **Rust (`aarch64-apple-darwin`)**:

```bash
cargo clippy --no-deps --all-targets --locked -- -D warnings
cargo test --release --locked
bash scripts/build-macos-app.sh           # builds dist/Dictor.app
bash scripts/build-macos-app.sh --install # + installs to /Applications/Dictor.app
bash scripts/build-macos-app.sh --package # + packages .zip and .dmg into dist/
```

On first launch on macOS, Settings opens with a prompt to grant **Accessibility** permission (for global `CGEventTap` and `Cmd+V` paste), and the system requests **Microphone** access on first recording. In the background the app runs in the Menu Bar, and appears in the Dock / `Cmd+Tab` while Settings or File Transcription is open.

#### Persistent code signing for `.app` releases (to preserve macOS permissions across updates)

Without a paid Apple Developer ID, CI releases use `ad-hoc` signing (`-`), which changes the binary `CDHash` on each update and causes macOS to reset *Accessibility* permission (`tccutil reset` in the updater). To preserve signing identity and permissions across updates:

1. Open **Keychain Access** on Mac → **Keychain Access → Certificate Assistant → Create a Certificate…** (`Name`: e.g. `Dictor Local Signing`, `Certificate Type`: *Code Signing*) and set **Always Trust** for code signing, or use a `Developer ID Application` certificate.
2. Export the certificate with its private key to `cert.p12` with a password and base64-encode it: `base64 -i cert.p12 | pbcopy`.
3. In GitHub repository settings (**Settings → Secrets and variables → Actions**), add:
   - `MACOS_CERT_P12` — base64 contents of `cert.p12`;
   - `MACOS_CERT_PASSWORD` — `.p12` password;
   - `MACOS_SIGN_IDENTITY` *(optional)* — exact certificate name or SHA-1 (defaults to the first certificate in the imported `.p12`).

If `MACOS_CERT_P12` is not set, the workflow falls back to `ad-hoc` signing.

Additional design docs: [Audio Import](specs/dictor-next.md) · [Dictation Spec](specs/001-tinyasr-desktop/spec.md) · [Resilience & Weak CPU](specs/002-resilience-and-weak-cpu/spec.md) · [macOS Port](specs/003-macos-port/spec.md) · [Concurrent File Import](specs/004-concurrent-file-import/spec.md) · [Safe Update & macOS Accessibility](specs/005-safe-update-and-accessibility/spec.md) · [One-Click Updater](specs/006-one-click-updater/spec.md) · [Modern Minimal UI](specs/007-modern-minimal-ui/spec.md) · [macOS UI Parity](specs/008-macos-ui-parity/spec.md).

---

## Licensing & Third-Party Components

**Dictor (`tinyasr-desktop`)** is licensed under the **[GNU General Public License v3.0 or later (`GPL-3.0-or-later`)](LICENSE)** because it uses and bundles **[tinyasr](https://github.com/dkaraush/tinyasr)** (`GPL-3.0-or-later`).

| Component | License | Source & Notes |
| :--- | :--- | :--- |
| **Dictor (`tinyasr-desktop`)** | `GPL-3.0-or-later` | Full source code in this repository and release archives — [LICENSE](LICENSE), [NOTICE](NOTICE) |
| **tinyasr + `en-ru-uk.tzf.gz` weights** | `GPL-3.0-or-later` | [dkaraush/tinyasr](https://github.com/dkaraush/tinyasr) (commit `074a3276`), sources in [`vendor/tinyasr/`](vendor/tinyasr/LICENSE); models trained primarily on [ESPnet YODAS v3](https://huggingface.co/datasets/espnet/yodas3) (`CC BY 3.0`) |
| **Silero VAD (`silero_vad.onnx.gz`)** | `MIT` | [snakers4/silero-vad](https://github.com/snakers4/silero-vad), `Copyright (c) 2020-present Silero Team` |
| **Symphonia** & **`symphonia-opus`** | `MPL-2.0` | [pdeljanov/Symphonia](https://github.com/pdeljanov/Symphonia), [symphonia-opus](https://crates.io/crates/symphonia-opus) — source links for exact `Cargo.lock` versions per MPL-2.0 §3.3 |
| **`cpal`**, **`windows-rs`**, **`objc2`**, **`crossbeam-channel`**, and other Rust crates | `Apache-2.0`, `MIT`, `BSD-2/3-Clause`, `Unicode-3.0`, `Zlib`, `0BSD`, `Unlicense` | Full crate list from `Cargo.lock`, `CC BY 3.0` notice (`matching.go` in `crossbeam-channel`), and full license texts in [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) |

---

## Keywords

`#tinyasr` `#zipformer` `#zipformer2` `#silerovad` `#silero-vad` `#rust` `#rustlang` `#rust-based` `#speechtotext` `#speech-to-text` `#speechrecognition` `#asr` `#offlineasr` `#offline-speech-recognition` `#voice-dictation` `#dictation` `#english` `#russian` `#windows` `#win32` `#macos` `#applesilicon` `#appkit` `#coreaudio` `#lowendpc` `#weak-cpu` `#cpu-inference` `#no-gpu` `#single-binary` `#symphonia` `#dictor`
