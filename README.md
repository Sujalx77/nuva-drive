<p align="center"><img src=".github/assets/logo.gif" width="82%" alt="Nuva Drive animated intro"></p>

<h1 align="center">Nuva Drive</h1>

<p align="center"><b>A fast, private, unlimited cloud drive powered by your Telegram account.</b><br>
100% pure Rust desktop app built with <code>eframe</code> / <code>egui</code> and <code>grammers</code> — zero Node.js, zero webview, near-0% idle CPU/GPU.</p>

<p align="center">
  <a href="https://github.com/Sujalx77/nuva-drive/releases/latest"><img src="https://img.shields.io/github/v/release/Sujalx77/nuva-drive?label=version&color=c2410c" alt="Latest release"></a>
  <a href="https://github.com/Sujalx77/nuva-drive/releases"><img src="https://img.shields.io/github/downloads/Sujalx77/nuva-drive/total?label=downloads&color=c2410c" alt="Total downloads"></a>
  <a href="https://github.com/Sujalx77/nuva-drive/stargazers"><img src="https://img.shields.io/github/stars/Sujalx77/nuva-drive?style=flat&label=stars&color=c2410c" alt="GitHub stars"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Rust-eframe%20%2F%20egui-c2410c" alt="Built with pure Rust and eframe/egui">
  <img src="https://img.shields.io/badge/Telegram-MTProto%20API-c2410c" alt="Official Telegram MTProto API">
</p>

<p align="center">
  <img src=".github/assets/hero.png" alt="Nuva Drive browsing cloud files with real thumbnails, top dropzone, search bar, and dark-forest sidebar">
</p>

<div align="center">

### Download

| | Windows x64 |
| --- | --- |
| **Portable Executable** | [NuvaDrive-v0.2.1-windows-x64.exe](https://github.com/Sujalx77/nuva-drive/releases/latest/download/NuvaDrive-v0.2.1-windows-x64.exe) |

[All releases](https://github.com/Sujalx77/nuva-drive/releases) · [SHA-256 checksums](https://github.com/Sujalx77/nuva-drive/releases/latest/download/SHA256SUMS.txt)

</div>

> [!IMPORTANT]
> **Nuva Drive** is published only here on [GitHub Releases](https://github.com/Sujalx77/nuva-drive/releases). It connects directly from your PC to Telegram's official MTProto API — **no third-party cloud server**, **no tracking**, and your `API_HASH` is stored securely in your **OS Credential Manager** (Windows Credential Manager / Keychain / Secret Service).

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>∞</h3>unlimited storage<br><sub>via Telegram Saved Messages</sub></td>
    <td align="center" width="25%"><h3>1,000+</h3>files &amp; 500 notes<br><sub>synced off the UI thread</sub></td>
    <td align="center" width="25%"><h3>~0%</h3>idle CPU / GPU<br><sub>adaptive Eco Mode throttling</sub></td>
    <td align="center" width="25%"><h3>0</h3>ads, popups, or telemetry<br><sub>100% pure Rust desktop app</sub></td>
  </tr>
</table>

## Grouped Settings &amp; Customization

Customize your experience cleanly with persistent settings saved across restarts — switch between **Light** (editorial cream + `#16231f` dark-forest sidebar) and **Dark** themes, configure your **default download folder** once (no repeated Save dialogs), and toggle **Auto-sync**, **Explorer reveal**, and **Eco Mode**.

<p align="center">
  <img src=".github/assets/settings.png" width="76%" alt="Nuva Drive grouped Settings modal with theme pill, default download folder, toggle switches, and update check">
</p>

## Why Nuva Drive

- **Real Telegram Cloud Storage.** Drag-and-drop files or click the wide top Dropzone to upload straight to your Telegram **Saved Messages**. Deleting a file on mobile automatically prunes it from Nuva Drive on sync.
- **Instant Previews &amp; Real Zoom.** Images auto-cache locally up to `1024×768` for crisp grid thumbnails and open in a landscape **16:9 preview lightbox** with working zoom (`-` / `+` / `Reset` / **`Ctrl + Wheel`**) and `←` / `→` keyboard navigation.
- **Saved Notes Tab.** View, search, copy, and paste/compose text notes &amp; links straight to your Telegram **Saved Messages** (`Ctrl+Enter` to send).
- **Hold-to-Select &amp; Batch Downloads.** Press and hold any card to enter Select Mode, then bulk **`Download (N)`** straight into your default folder with a live progress bar — Explorer opens **once** when the batch finishes.
- **Security Hardened.**
  - `API_HASH` stored in **OS Credential Manager** via `keyring` (never plaintext on disk)
  - Direct `explorer.exe` launch (no `cmd.exe` shell command injection)
  - Strict filename sanitization against path traversal (`..`, `/`, `\`, reserved chars)
  - Per-session random 128-bit auth token on the loopback HTTP Range media streaming proxy (`127.0.0.1`)
  - Pinned `Cargo.lock` for reproducible builds

## Getting Started

1. Download **`NuvaDrive-v0.2.1-windows-x64.exe`** from [Releases](https://github.com/Sujalx77/nuva-drive/releases/latest) (or build from source below).
2. Get your free **`API ID`** and **`API Hash`** from [my.telegram.org](https://my.telegram.org) → **API development tools**.
3. Open **Nuva Drive**, click **Connect Telegram**, enter your credentials &amp; phone number (`+countrycode`), and verify the login code.
4. Your session stays saved locally — future launches reconnect and sync automatically.

## Build from Source

```bash
git clone https://github.com/Sujalx77/nuva-drive.git
cd nuva-drive
cargo build --release
```

On Windows with spaces in the user path, `rust-toolchain.toml` pins `1.93.1-x86_64-pc-windows-msvc`.

---

<p align="center"><sub>Made by <b>Sujalx77</b> · Built with pure Rust, <code>eframe</code>/<code>egui</code>, <code>tokio</code>, and <code>grammers</code></sub></p>
