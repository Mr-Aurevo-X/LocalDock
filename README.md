# PC Command | Dev

> **Beta.** PC Command | Dev is in beta: it works, but expect rough edges. Please report problems in the [issues](https://github.com/MrAurevo/Hub-Dev/issues).

A local-only launcher for the dev servers on your Windows PC: register your projects, start and stop them, see every port that is open on loopback, and keep a few text tools at hand.

**Formerly Hub Dev, and LocalDock before that.** The repository keeps the name Hub-Dev, and the installed files and folders keep the name LocalDock, so an update keeps your registered apps.

[![Latest release](https://img.shields.io/github/v/release/MrAurevo/Hub-Dev?style=flat-square&label=&color=e53935)](https://github.com/MrAurevo/Hub-Dev/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square)](LICENSE)
![Platform: Windows 10/11](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-informational?style=flat-square)

![PC Command | Dev](docs/screenshots/ui.png)

The Linux edition is a separate app: [Hub Dev for Linux](https://github.com/MrAurevo/Hub-Dev-Linux).

## Features

- **Home**: number of open ports, your registered apps, and the trusted folders (roots) PC Command | Dev may scan, with **Browse** and **Scan**.
- **Scan** a trusted folder, or the whole PC: finds Node projects (npm, pnpm, Yarn, Bun), Django, FastAPI, Flask, Streamlit, Laravel, Rails, Docker Compose and Makefile projects, and proposes them; nothing is registered until you click **Add**. A project's own Python virtual environment is used when it has one.
- **Start / Stop**: runs the app's dev server and steers it to `127.0.0.1` (Vite, Next.js, Uvicorn); a running app that still listens beyond loopback is flagged **LAN EXPOSED**.
- **Open ports**: every loopback listener with process name, path, command line and how long it has been open; open it in the browser or stop the process (after confirmation).
- **Tools**: compare two texts or files; keep named text snippets, with import and export; format or minify JSON; sort and check a `.env` file; indent and check a Lua script (with your own `luac` when it is installed). Files you open there are only read.
- **History**: a local log of scans, registrations, starts, stops and kills on this PC.
- French and English interface, chosen in the app.
- PC Command | Dev itself listens on no port, runs no web portal and has no account.

## Download

Get the latest version from [Releases](https://github.com/MrAurevo/Hub-Dev/releases/latest):

- **`LocalDock_<version>_x64-setup.exe`**: the installer. It installs for the current user, without administrator rights, and adds a Start menu shortcut. Uninstall it from Windows Settings › Apps. To update, run the newer installer: your registered apps are kept.

Check the download against the SHA-256 published with the release:

```powershell
Get-FileHash .\LocalDock_0.2.0_x64-setup.exe -Algorithm SHA256
```

```bash
sha256sum LocalDock_0.2.0_x64-setup.exe
```

PC Command | Dev needs the Microsoft Edge WebView2 runtime, which Windows 10 and 11 normally include; the installer fetches it if it is missing.

> [!NOTE]
> **SmartScreen or antivirus warning?** The app is not code-signed, so Windows SmartScreen may warn about an unknown publisher, and an antivirus may flag it by mistake (false positive). Check that the file comes from the [releases](https://github.com/MrAurevo/Hub-Dev/releases) and that its SHA-256 matches the one published there, then choose "More info" › "Run anyway". If it does not match, do not run it. Never turn off your antivirus for it: when in doubt, build it from source.

Requirements: Windows 10 or 11, 64-bit.

## Privacy

- No telemetry, no account, no analytics.
- The only network request PC Command | Dev makes on its own is the optional version check: it reads the latest release from `api.github.com`. Turn it off in **About**; then PC Command | Dev makes no network request except the links you click.
- Everything stays on this PC: your registered apps in `%APPDATA%\LocalDock\apps.json`, the history in `%APPDATA%\LocalDock\history.json`, your snippets in `%APPDATA%\LocalDock\snippets.json`, and your language and update-check choice in `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` (shared with other Mr-Aurevo-X apps). **About** lists these paths.

Details: [PRIVACY.md](PRIVACY.md).

## Build from source

You need stable Rust (MSVC toolchain) and the WebView2 runtime; Python with pytest runs the UI and packaging checks.

```powershell
cargo test --workspace
python -m pytest -q tests
cargo build --release -p localdock
.\Lancer.cmd
```

Installer (NSIS) and portable zip:

```powershell
cargo install tauri-cli --version "^2" --locked
.\scripts\build-installer.ps1
.\scripts\package-localdock-zip.ps1
```

The installer lands in `target\release\bundle\nsis\`, the zip in `_artifacts\`. Both scripts remap source paths (`scripts\release-rustflags.ps1`) so the binaries carry no path from your user profile or checkout. More: [docs/THREAT-MODEL.md](docs/THREAT-MODEL.md), [RELEASES.md](RELEASES.md), [ISOLATION.md](ISOLATION.md), [docs/QA-SMOKE.md](docs/QA-SMOKE.md).

## Support the project

If PC Command | Dev saves you time, you can support the author: https://mraurevo.com/#support. Donations are voluntary, not a license fee, and buy no support, update or right; see [TERMS.md](TERMS.md).

## Security

Please report vulnerabilities privately: see [SECURITY.md](SECURITY.md).

## Contributing

Issues are welcome (bugs, ideas); pull requests are not accepted. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Disclaimer

> [!IMPORTANT]
> **Provided as is, without warranty of any kind.** You use it at your own risk. To the extent permitted by law, the author is not liable for any damage or loss of data.
>
> **The only official downloads are the [releases of this repository](https://github.com/MrAurevo/Hub-Dev/releases).** The author is not responsible for copies, modified versions or downloads offered anywhere else.

## License

PC Command | Dev is free software under the GNU General Public License, version 3 or later: GPL-3.0-or-later, see [LICENSE](LICENSE). Third-party components are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); name and logo in [TRADEMARK.md](TRADEMARK.md).

Versions 0.1.6 and earlier were released under the PolyForm Noncommercial License 1.0.0 and stay under that licence.

---

https://mraurevo.com
