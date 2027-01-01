# Release channels

PC Command | Dev ships through the GitHub Releases of this repository:

**https://github.com/MrAurevo/Hub-Dev/releases**

Each release carries:

| Asset | What it is |
|:--|:--|
| `LocalDock_<version>_x64-setup.exe` | **Recommended.** NSIS installer: per-user install (no admin), Start-menu shortcut, uninstaller. |
| `LocalDock.zip` | Portable build of the same version: extract anywhere and run `localdock.exe`. |
| `SHA256SUMS.txt` | The SHA-256 checksum of every other file of the release. |

Updates are never downloaded by the app: when the optional version check finds a newer release, it only offers to open the release page.

## Checking a download

Compare the installer's checksum with its line in `SHA256SUMS.txt`:

```powershell
Get-FileHash .\<installer>.exe -Algorithm SHA256
```

The two values must match. If they do not, delete the file and download it again from the release
page.

## Stable

Production tags (`vX.Y.Z`) on the default branch. GitHub "Latest" non-prerelease. Use this unless you are testing.

## Beta

Prerelease tags named `*-beta.*` (GitHub prerelease flag). Expect breakage. Not for daily machines.

## Nightly / Dev

Convention only: `nightly-YYYYMMDD`. There is no automated nightly pipeline; dev builds are not published.

## Isolation

Keep the installer of a known-good version and use Windows Sandbox when you want the app to outlive host OS churn. See `ISOLATION.md`.
