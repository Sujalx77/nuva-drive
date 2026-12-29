# Nuva Drive

A fast, lightweight, **100% pure Rust** desktop cloud storage app built with `eframe`/`egui`.

- **Top-nav dark layout** with warm orange accent and full theme support
- **Native OS window frame** (Minimize, Maximize, Close)
- **Unlimited Telegram Cloud** framing (Phase 1) with an extensible multi-cloud `StorageProvider` architecture ready for **Google Drive** (Phase 2)
- **Local Telegram API credential config** persisted securely in your OS config folder (`%APPDATA%\NuvaDrive\config.env` on Windows, `~/.config/nuva-drive/config.env` on macOS/Linux) — never committed to Git
- **Drag-and-drop uploads**, native file & folder pickers, **Grid / List** views, sorting, `Ctrl+K` search, **Starred / Recent / Trash**, and bulk actions
- **Universal File Preview** lightbox (images with zoom & Prev/Next navigation, text/code preview, video/audio system player launch, and Open Externally / Show in Folder)
- **60fps native animations** in `src/motion.rs`

> **Status:** Active development — **no GitHub release published yet**.

## Build & Run

```bash
cargo check
cargo run
```

For an optimized standalone binary:

```bash
cargo build --release
```

On Windows with spaces in the user directory, [rust-toolchain.toml](rust-toolchain.toml) pins the MSVC toolchain (`1.93.1-x86_64-pc-windows-msvc`).

## Roadmap
- [x] Pure Rust top-nav dark UI (`Nuva Drive`) + native window frame
- [x] Drag-and-drop, universal file preview, 60fps animations
- [x] `StorageProvider` multi-cloud abstraction & local Telegram API config persistence
- [x] Background Telegram MTProto login & folder sync worker (`grammers`)
- [x] Local HTTP/1.1 Range media streaming proxy (`tokio`)
- [ ] Phase 2: Google Drive OAuth 2.0 + Drive API v3 provider
