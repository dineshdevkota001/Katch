# Contributing to Katch

## Architecture

Single-binary Kirigami/QML app with a Rust engine (`src/`):

| File | Role |
|------|------|
| `main.rs` | Qt/QML entry point |
| `application.rs` | Lifecycle, URI handoff, extension bridge |
| `qt_bridge.rs` | cxx-qt models (`QueueModel`, `AddController`, `SettingsStore`, `AppController`) |
| `qml/` | Kirigami window, queue, add-download, settings |
| `download.rs` | `DownloadManager`: queue, tokio engines (`EngineMsg` channel), pause/resume/cancel/retry, atomic JSON persistence |
| `download_cli.rs` | aria2c/wget file downloads |
| `settings.rs` | JSON settings under `$XDG_CONFIG_HOME/katch/` |

Threading rule: network I/O runs on a dedicated tokio runtime and only sends
`EngineMsg` over a channel; UI work is polled on the Qt thread via `ui_exec`.

## Commands

```bash
cargo fmt --check          # must be clean
cargo clippy --all-targets -- -D warnings   # must be zero warnings
cargo test -- --test-threads=1   # serial: the UI executor is thread-local
```

Disk cleanup: `target/` and `build/` are safe to delete anytime (regenerable).
Keep `.flatpak-builder/` — it caches vendored crate downloads, so the
next Flatpak build skips the ~10 min re-download.

CI (`.github/workflows/ci.yml`) runs all three on push/PR.

## UI changes

Use Kirigami pages and FormCard settings. Keep the existing gettext catalog
(`katch`); QML strings go through `App.i18n(...)`.

## Releases (maintainers, Flatpak-only)

```bash
# 1. Bump version in Cargo.toml + metainfo, commit, push, tag (e.g. v1.2.0)
# 2. Regen vendored sources after every Cargo.lock change:
python3 build-aux/gen-cargo-sources.py
# 3. Smoke-test locally if you like (incremental, no force-clean, no bundle):
flatpak run org.flatpak.Builder --user --install \
  build build-aux/com.dineshdevkota001.katch.json
```
