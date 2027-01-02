# Changelog

## 0.3.3

- Vite, Next and Uvicorn projects started through a `package.json` script (npm, pnpm, yarn or bun) now get the local
  address, so they listen on this PC only (127.0.0.1). Scripts that chain several commands, use workspace or folder
  options, or already set an address are left as they are.
- The open button now finds a server that only answers on `localhost` (IPv6).

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 0.3.2

- **Hub Dev is now called PC Command | Dev**, like the other PC Command apps. It is the same app: installing this
  version updates Hub Dev, renames its shortcuts and keeps your registered apps.
- The project page is now https://github.com/MrAurevo/Hub-Dev. The old address still leads there.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 0.3.0

- **LocalDock is now called Hub Dev.** It is the same app: installing this version updates LocalDock and keeps your
  registered apps. Its folders, installer file and repository keep the old name.
- Same look as the other Mr-Aurevo apps: side bar, tabs, buttons, and the Outfit and JetBrains Mono fonts, now shipped
  with the app.
- New **Tools** tab: compare two texts, keep text snippets, format JSON, sort and check a `.env` file, indent and check
  a Lua script.
- Scan finds many more projects: FastAPI, Flask, Streamlit, Laravel, Rails, Docker Compose, Makefile and Bun, more
  `package.json` scripts, and the project's own Python virtual environment. **Scan the whole PC** looks on every disk.
- Scan no longer stops at the first unreadable folder or broken `package.json`.
- The installed app no longer opens a black console window beside its own.
- Stop also ends the server started by `npm`, `pnpm` or `yarn`, not only the launcher.
- Starting an app no longer depends on Git Bash being installed.
- Ports held by Docker or WSL can no longer be killed from the app; Docker Compose projects are stopped through Docker.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 0.2.4

- **Updates: this version is needed to keep seeing new versions after the project moves to its new GitHub home, MrAurevo.**
  The update check now follows GitHub's redirect to the new address; earlier versions do not, and will no longer report
  new versions after the move. Release pages are accepted from both addresses.
- The title bar shows the app name and version.
- The author's name is now shown as Mr-Aurevo.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 0.2.3

- New app icon.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 0.2.2

- Crypto tips: the dialog now works the same way in every app; the Discord and tips buttons no longer open twice per click; XRP and XLM are shown with no destination tag or memo.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 0.2.1

- About and the shared interface files carry the GPL notice; the window resize edges no longer get in the way of the window buttons, and dialogs are centred.
- French: the registry buttons read « Retirer » (remove from the list, the file stays) and « Ajouter »; « Boucle locale uniquement ».
- English: the legal tabs read "Legal notice" and "Notices"; "New version {ver} available".
- Legal: the in-app terms now say they are governed by Belgian law, like `TERMS.md`.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 0.2.0

- License changed to GPL-3.0-or-later. Versions 0.1.6 and earlier stay under the PolyForm Noncommercial License 1.0.0.
- New legal files: `SECURITY.md` (private vulnerability reporting), `THIRD_PARTY_NOTICES.md`, rewritten `TERMS.md`, `PRIVACY.md`, `TRADEMARK.md` and `NOTICE`. The installer shows the GPL and ships `LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md` and `TRADEMARK.md`; the portable zip carries them too.
- About: source code link, GPL notice and "provided as is, without warranty".
- Crypto tips window: donation terms shown (voluntary, not a license fee, no refund, check address and network); XRP marked "no destination tag", XLM "no memo".
- French and English everywhere: window controls, tooltips, the source link label and error messages now follow the language switch; a test checks that both languages have the same keys.
- The version check sends `LocalDock/<version>` as User-Agent.
- Dependencies updated for RustSec advisories (`serde_json`, `url`, `cookie` and others).
- Issues are welcome; pull requests are not accepted (issue templates added, the auto-close workflow removed).
- Test fixtures no longer contain personal paths.

## 0.1.6 and earlier

See the [GitHub Releases](https://github.com/MrAurevo/Hub-Dev/releases).
