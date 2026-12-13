<p align="center">
  <img src="logo.png" alt="Vibrain Commander Logo" width="220" />
</p>

<h1 align="center">Vibrain Commander</h1>

<p align="center">
  <strong>Fast, keyboard-first dual-pane desktop file explorer & SFTP client built in 100% Rust.</strong><br/>
  Inspired by the efficiency of <em>Norton Commander</em> and <em>FileZilla</em>, with a crisp, sharp modern GUI.
</p>

<p align="center">
  <a href="https://commander.vibrain.id"><img src="https://img.shields.io/badge/website-commander.vibrain.id-1A73E8.svg" alt="Website" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-green.svg" alt="MIT License" /></a>
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20egui-orange.svg" alt="Built with Rust + egui" />
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-blue.svg" alt="Platform Windows" />
</p>

---

## Features

- **Dual-Pane Power**: Side-by-side independent panels (`Tab` to switch, `Ctrl+U` to swap, `Alt+S` to sync) with clickable breadcrumb trails and virtualized rendering for folders with 10,000+ files.
- **Classic Function Key Workflow (`F1–F10`)**:
  - `F1` Help & Keybindings · `F2` Quick Actions Menu
  - `F3` Built-in **Text & Hex File Viewer** (with search, line numbers, & word-wrap)
  - `F4` / `Shift+F4` Edit / Create & Edit in external editor
  - `F5` Copy · `F6` / `Shift+F6` Move / Quick Rename · `F7` New Folder (supports nested `a/b/c`)
  - `F8` / `Shift+F8` Move to Windows Recycle Bin / Permanent Delete · `F10` Quit
- **Built-in SFTP Client (FileZilla-Style, `Ctrl+K`)**:
  - Pure Rust SSH/SFTP (`russh` + `russh-sftp`) — zero OpenSSL/libssh2 dependency!
  - **Site Manager** with saved profiles, **Password** & **SSH Private Key** (`id_ed25519` / `id_rsa`) auth.
  - Browse remote POSIX folders, preview remote files (`F3`), recursive **Upload / Download** (`F5`) with live byte progress bar, cancel, and overwrite/skip conflict resolution.
- **Native Windows Integration**:
  - Instant Drive Picker (`Alt+F1` / `Alt+F2`) with volume labels & storage usage bars.
  - Native Windows Recycle Bin, hidden/system attribute toggle (`Ctrl+H`), mini command bar (`>_`) with built-in `cd`, and single standalone `.exe` (~10 MB, no console window).
- **Auto-Update with Silent Install**: Automatic background check on startup + manual `Options → Check for Updates`. Downloads the latest release with a live progress bar and installs completely silently (Inno Setup `/VERYSILENT` for Installed, hidden auto-extract & relaunch for Portable preserving `config.toml`).
- **Light & Classic Norton Commander Themes**: Instant switch between crisp modern **Light** mode and iconic **Classic Norton Commander** navy-blue/cyan/yellow mode right from the top bar, persisted in `config.toml`.

---

## Download & Installation (Windows x64)

Download the latest release from [commander.vibrain.id](https://commander.vibrain.id) or the **GitHub Releases** page:
- **Installer (`VibrainCommander-1.0.0-win64-setup.exe`)** — Standard Windows installer with Start Menu & Desktop shortcuts, silent auto-update support, and native uninstaller.
- **Portable (`VibrainCommander-1.0.0-win64-portable.zip`)** — Extract anywhere (including USB drives) and run `VibrainCommander.exe`. Includes `portable.flag` so `config.toml` stays inside the portable folder instead of `%APPDATA%`.

---

## Quick Start (Build from Source)

### Prerequisites (Windows)
- [Visual Studio 2022 Build Tools](https://visualstudio.microsoft.com/downloads/) (*Desktop development with C++*)
- [Rust toolchain](https://rustup.rs/) (`stable-x86_64-pc-windows-msvc`)

See [doc/01-setup-windows.md](doc/01-setup-windows.md) for a step-by-step fresh Windows setup guide.

### Build & Run
```powershell
git clone https://github.com/vibrainstudioofficial/vibrain-commander.git
cd vibrain-commander

# Run unit tests
cargo test

# Build optimized standalone executable (no console window)
cargo build --release

# Launch Vibrain Commander
.\target\release\commander.exe

# Package Portable ZIP + Windows Setup.exe (requires Inno Setup 6)
powershell -ExecutionPolicy Bypass -File .\scripts\package.ps1
```

---

## Keybindings Cheat Sheet

| Shortcut | Action |
|---|---|
| `Tab` | Switch active panel (Left ↔ Right) |
| `Alt+F1` / `Alt+F2` | Drive Picker for Left / Right panel |
| `Ctrl+K` | Open **SFTP Site Manager** |
| `Insert` / `Space` / Right-Click | Toggle select item |
| `+` / `-` / `*` / `Ctrl+A` | Wildcard select / unselect / invert / select all |
| `F3` / `F4` | View file (Text/Hex) / Edit file |
| `F5` / `F6` / `Shift+F6` | Copy (Upload/Download) / Move / Quick Rename |
| `F7` / `F8` / `Shift+F8` | New Folder / Recycle Bin / Permanent Delete |
| `Ctrl+F3`..`Ctrl+F7` | Sort by Name, Extension, Modified, Size, Unsorted |
| `Ctrl+H` / `/` | Toggle Hidden & System files / Quick Filter |
| `Ctrl+U` / `Ctrl+R` | Swap panels / Refresh |

---

## Documentation

Full technical documentation lives in [`doc/`](doc/README.md):
- [Setup Guide (Windows Fresh Install)](doc/01-setup-windows.md)
- [Requirements & Feature Scope](doc/02-requirements.md)
- [Technical Architecture](doc/03-architecture.md)
- [UI Design & Keybindings](doc/04-ui-and-keybindings.md)
- [Development Plan & Testing](doc/05-development-plan.md)
- [SFTP Client Guide](doc/06-sftp.md)
- [Auto-Update & Silent Install](doc/07-auto-update.md)

---

## Contributing

Contributions, bug reports, and feature ideas are very welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

## License

Released under the [MIT License](LICENSE). Copyright © 2026 **Vibrain**.
