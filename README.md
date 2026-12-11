# LocalDock

[![License: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-blue)](LICENSE)

**Local-only** launcher for loopback dev servers.  
**Free** · **100% local-first** · **Mr-Aurevo-X** · updates **not guaranteed**

[Download the installer](https://github.com/Mr-Aurevo-X/LocalDock/releases/latest) — `LocalDock_0.1.6_x64-setup.exe` (or portable zip `LocalDock.zip`) · **v0.1.6**  
[All releases](https://github.com/Mr-Aurevo-X/LocalDock/releases)

**Linux:** use **[Hub Dev](https://github.com/Mr-Aurevo-X/Hub-Dev-Linux)** — not LocalDock.

![LocalDock](docs/screenshots/ui.png)

## Overview

- **Home** — open-port count, manually registered apps, trusted roots + **Browse** / scan
- **Open ports** — process name, path, command line, how long it has been open
- **History** — local log on **this PC**
- In-app FR | EN · Void Glow chrome (`min` / `max` / `close`)

## Why LocalDock

- Free (non-commercial use, `LICENSE`) — no account, no subscription
- Local-first — **no publisher telemetry**, **no HTTP portal**
- LocalDock itself listens on **no** port; child apps are steered to `127.0.0.1`
- Only off-machine call: GitHub version check **if you leave it on** in About (read-only, no download)
- The registry (`apps.json`) is **this PC / this Windows account** — absolute paths do not follow you to another machine

## On your PC

| What | Where |
|------|-------|
| **App** | Installer `LocalDock_<version>_x64-setup.exe` (per-user, no admin) or portable zip |
| Registry | `%APPDATA%\LocalDock\apps.json` |
| History | `%APPDATA%\LocalDock\history.json` |
| Prefs | `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` (shared across apps) |

## Install

1. Download `LocalDock_<version>_x64-setup.exe` from the [latest release](https://github.com/Mr-Aurevo-X/LocalDock/releases/latest) and run it: per-user install (no admin rights), Start menu shortcut, uninstall from Settings → Apps  
2. Update: run the newer setup (your app registry stays in `%APPDATA%\LocalDock\`)

**Portable**: [`LocalDock.zip`](https://github.com/Mr-Aurevo-X/LocalDock/releases/latest/download/LocalDock.zip), extract anywhere and run `Lancer.cmd` (or `localdock.exe`).

Windows may show a warning: binaries are **not signed**. That is **SmartScreen**, not an antivirus “virus” verdict.

## Official version only

The only build I stand behind:

**https://github.com/Mr-Aurevo-X/LocalDock**

A fork or modified copy elsewhere is **not** my version — I am not responsible for it.  
Software **as is**, without warranty — see `LICENSE` and `PRIVACY.md`.

## Legal

- **100% free** (non-commercial use, PolyForm Noncommercial 1.0.0)
- **Local-first** — no publisher telemetry
- **Updates not guaranteed** — optional GitHub check, no auto-install
- **Copyright © 2026 Mr-Aurevo-X**

In-app About: terms, privacy, notices, licenses, local paths.

## Build from source

Stable Rust + WebView2 (Windows).

```powershell
cargo test -p localdock-core
cargo build --release -p localdock
.\Lancer.cmd
```

Windows installer (NSIS, needs `cargo install tauri-cli --version "^2"`):

```powershell
cd src-tauri
cargo tauri build   # -> target\release\bundle\nsis\LocalDock_<version>_x64-setup.exe
```

```powershell
.\scripts\package-localdock-zip.ps1
.\scripts\check-no-network-deps.ps1
```

Docs: `docs/SECURITY.md` · `RELEASES.md` · `ISOLATION.md` · `docs/QA-SMOKE.md`

## Support (optional)

If you like the work, a coffee — otherwise just enjoy.

[![Discord](https://img.shields.io/badge/Discord-Mr--Aurevo--X-5865F2?style=for-the-badge&logo=discord&logoColor=white&labelColor=050807)](https://discord.com/users/406891052516114442)
[![Crypto](https://img.shields.io/badge/Crypto-dons_·_tips-f7931a?style=for-the-badge&logo=bitcoin&logoColor=050807&labelColor=050807)](https://github.com/Mr-Aurevo-X#user-content-support)

---

Dreamed by **Mr-Aurevo-X**. Cursor made the dream real.

## License

LocalDock is licensed under the [PolyForm Noncommercial License 1.0.0](LICENSE) (non-commercial use only).  
See [`LICENSE`](LICENSE), [`NOTICE`](NOTICE) and [`TRADEMARK.md`](TRADEMARK.md). Copyright (c) 2026 Mr-Aurevo-X.
