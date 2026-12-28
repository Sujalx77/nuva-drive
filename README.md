# Nuva Drive

A fast, lightweight, **100% pure Rust** desktop cloud storage UI inspired by Telegram Drive, built with `eframe`/`egui`.

- **OLED Pure Black** dark theme with a live **Pure Black / Soft Slate** toggle
- **Native OS window frame** (Minimize, Maximize, Close)
- **Unlimited Telegram Cloud** storage framing (Phase 1) with an extensible multi-cloud roadmap for **Google Drive** (Phase 2)
- **Drag-and-drop uploads**, native file & folder pickers, live **Grid / List** view toggle, sorting, `Ctrl+K` search, **Starred / Recent / Trash**, and bulk actions
- **Universal File Preview** lightbox supporting images (with zoom & Prev/Next navigation), text/code files, video/audio (with system player launch), and any local file type

> **Status:** Early preview — **no release published yet**. Currently implements the interactive native desktop shell, local file management, drag-and-drop, and universal previews.

## Build & Run

```bash
cargo run
```

For an optimized standalone binary:

```bash
cargo build --release
```

On Windows with spaces in the user directory, [rust-toolchain.toml](rust-toolchain.toml) pins the MSVC toolchain (`1.93.1-x86_64-pc-windows-msvc`).

## Roadmap
- [x] Pure Rust OLED dark desktop UI (`Nuva Drive`)
- [x] Native window frame, drag-and-drop, universal file preview
- [ ] Live Telegram MTProto sync & channel-backed folders (`grammers`)
- [ ] Local HTTP Range media streaming proxy
- [ ] Phase 2: Google Drive OAuth 2.0 provider
