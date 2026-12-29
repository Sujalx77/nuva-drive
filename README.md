# Nuva Drive

A fast, lightweight, **100% pure Rust** desktop cloud storage app powered by your **Telegram account** — built with `eframe`/`egui` and `grammers`.

- **Relay-inspired editorial layout:** `#16231f` dark-forest sidebar, warm cream canvas, single coral-orange accent (`#F17347`), plus Light / Dark theme toggle
- **Unlimited Telegram Cloud storage:** upload, sync, auto-cache thumbnails, preview, and download files directly via the official Telegram MTProto API (`Saved Messages`)
- **Saved Notes tab:** view, search, copy, and compose/paste text messages straight to Telegram Saved Messages
- **Universal landscape 16:9 preview:** real image zoom (`-`/`+`/`Reset`/`Ctrl+Wheel`), Prev/Next keyboard navigation, text/code preview, loopback HTTP Range streaming proxy, `Download to…` with auto-reveal in Explorer
- **Smart Eco Mode:** drops to ~0% CPU/GPU when minimized or idle, full 60fps when active
- **Clean grouped Settings window:** Color theme (`System`/`Light`/`Dark`), Language, Default download folder, Auto-sync & Reveal toggles, Updates check
- **Built-in `Customize` panel** to show/hide sections on the Drive page

> **Status:** Active development — **no public GitHub release published yet**.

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
