# Changelog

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

See the [GitHub Releases](https://github.com/Mr-Aurevo-X/LocalDock/releases).
