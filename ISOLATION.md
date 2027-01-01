# Isolated runtime (Windows)

PC Command | Dev is a **Windows desktop** app built with **Tauri v2**: a small native Rust binary that renders its HTML/JS UI with the **Microsoft Edge WebView2 Runtime** (built into Windows 10/11). It needs no Python and no admin rights. It only talks to loopback addresses (`127.0.0.1`) of the dev servers you register, plus the optional GitHub version check.

A Linux Docker image cannot run it. Isolation means a **frozen Windows runtime**, not a container OS swap.

## 1. Keep a known-good installer

Each GitHub Release ships `LocalDock_<version>_x64-setup.exe` (NSIS, per-user install). Keep the installer of a version that works for you: reinstalling it restores that exact build. Preferences live outside the install folder and survive reinstalls. The release also ships `SHA256SUMS.txt`: keep it with the installer to check the file before reinstalling (see `RELEASES.md`).

## 2. Windows Sandbox

Create a `.wsb` file (example):

```xml
<Configuration>
  <MappedFolders>
    <MappedFolder>
      <HostFolder>C:\path\to\folder-with-setup</HostFolder>
      <ReadOnly>true</ReadOnly>
    </MappedFolder>
  </MappedFolders>
  <LogonCommand>
    <Command>cmd.exe /c echo Run LocalDock_*_x64-setup.exe from the mapped folder</Command>
  </LogonCommand>
</Configuration>
```

Run the setup inside the sandbox. Windows Sandbox includes WebView2 on current Windows builds; on older ones, install the WebView2 Runtime first.

## 3. Building from source

Toolchain: Rust stable and the Tauri CLI 2 (`cargo install tauri-cli --version "^2" --locked`); Rust crates are locked in `Cargo.lock`. `scripts\build-installer.ps1` (which runs `cargo tauri build`) produces the same NSIS installer, and `scripts\package-localdock-zip.ps1` the portable zip; both remap source paths so no local path is compiled in. No Node.js is needed.

## 4. No OS-forever promise

The publisher does **not** guarantee future Windows builds. Keeping an installer + sandbox is how the app stays usable without waiting for patches.

## 5. Windows SmartScreen ("potentially unsafe")

Windows may flag the app as **potentially unsafe** or show "Windows protected your PC": official installers are **not Authenticode-signed** (no paid publisher code-signing certificate) and may lack Microsoft download reputation. That is a **SmartScreen reputation warning**, not an antivirus malware verdict. You can build from source if you prefer. Check the installer against `SHA256SUMS.txt` from the same release. See also `TERMS.md`.
