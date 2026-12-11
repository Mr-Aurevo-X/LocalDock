# Release channels

LocalDock ships through the GitHub Releases of this repository:

**https://github.com/Mr-Aurevo-X/LocalDock/releases**

Each release carries:

| Asset | What it is |
|:--|:--|
| `LocalDock_<version>_x64-setup.exe` | **Recommended.** NSIS installer: per-user install (no admin), Start-menu shortcut, uninstaller. |
| `LocalDock.zip` | Portable build of the same version: extract anywhere and run `localdock.exe`. |

Updates are never downloaded by the app: when the optional version check finds a newer release, it only offers to open the release page.

## Stable

Production tags (`vX.Y.Z`) on the default branch. GitHub "Latest" non-prerelease. Use this unless you are testing.

## Beta

Prerelease tags named `*-beta.*` (GitHub prerelease flag). Expect breakage. Not for daily machines.

## Nightly / Dev

Convention only: `nightly-YYYYMMDD`. No public automated nightly pipeline in this inner-source model. Dev builds stay with the owner.

## Isolation

Keep the installer of a known-good version and use Windows Sandbox when you want the app to outlive host OS churn. See `ISOLATION.md`.
