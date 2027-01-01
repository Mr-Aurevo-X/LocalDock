# Privacy — PC Command | Dev

Publisher: Mr-Aurevo-X · Product: PC Command | Dev

PC Command | Dev runs on your PC. It has no account, no analytics, no telemetry and no crash
reporting. The publisher (Mr-Aurevo-X) runs no server and receives no data from the app.

## 1. Network connections made by PC Command | Dev

PC Command | Dev itself listens on no port. It makes one kind of outbound connection:

| When | Host | What is sent |
|---|---|---|
| At startup, and when you turn the check back on in About, **only if** "Check for new versions on GitHub" is on (it is on by default) | `api.github.com` | One HTTPS `GET /repos/MrAurevo/Hub-Dev/releases/latest`, made with the `curl.exe` that ships with Windows. GitHub sees your IP address, a `User-Agent` header naming PC Command \| Dev and its version, and standard HTTPS headers. Nothing about your projects, paths or settings is sent. [GitHub's privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement) applies. |

Turn the check off in About and PC Command | Dev makes no outbound connection at all.

## 2. Links you choose to open

These open in your default browser, only when you click them. The site you open sees what any
browser visit sends (at least your IP address) under its own privacy policy:

- `github.com` — the PC Command | Dev repository and releases (About, update banner);
- `discord.com` — the optional Discord button;
- `http://127.0.0.1:<port>` / `http://localhost:<port>` — your own local dev servers ("Open").

The crypto tips window only copies an address to your clipboard. Nothing is sent.

## 3. Things PC Command | Dev does not control

- **Apps you start.** The dev servers you register run as normal programs. PC Command | Dev steers them
  to `127.0.0.1`, but whatever network traffic they make (package managers, APIs) is theirs.
- **Installer.** If the Microsoft Edge WebView2 Runtime is missing (rare on Windows 10/11), the
  installer downloads Microsoft's WebView2 bootstrapper from Microsoft.
- **WebView2.** The interface is rendered by Microsoft Edge WebView2, a Windows component governed
  by Microsoft's own privacy terms and your Windows diagnostic settings.

## 4. Data stored on your PC

| Path | Content |
|---|---|
| `%APPDATA%\LocalDock\apps.json` | Trusted root folders and registered apps (name, folder, command, arguments, preferred port) |
| `%APPDATA%\LocalDock\history.json` | The last 80 local actions (add root, scan, register, start, stop, kill, remove) with time and app name, folder or port |
| `%APPDATA%\LocalDock\snippets.json` | The text snippets you save in Tools (name, tags, text), as plain text; created on first save |
| `%APPDATA%\LocalDock\apps.json.invalid-<time>` | Only if a registry ever fails validation at startup: the refused file, kept aside |
| `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` | Language and update-check choice, shared with other Mr-Aurevo-X apps |
| `%LOCALAPPDATA%\dev.localdock.app\` | WebView2 browser data (cache) created by Windows for the interface |
| `%LOCALAPPDATA%\LocalDock\` | The installed program (installer version) |

The registry, history and snippets paths are also shown in About → "Local paths".

## 5. Deleting everything

1. Uninstall PC Command | Dev from Windows Settings → Apps (or delete the portable folder).
2. Delete `%APPDATA%\LocalDock\` and `%LOCALAPPDATA%\dev.localdock.app\`.
3. Delete `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` if no other Mr-Aurevo-X app uses it.

Because the publisher holds no data about you, there is nothing to request or erase on the
publisher's side.

## 6. Contact

Questions: open an issue on <https://github.com/MrAurevo/Hub-Dev/issues>.
Security problems: see [`SECURITY.md`](SECURITY.md) (private reporting).
