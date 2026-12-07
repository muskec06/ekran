# Installing Ekran

Release binaries for Linux (x86_64, arm64), macOS (arm64, x86_64) and Windows
(x86_64) are on [GitHub Releases](https://github.com/muskec06/ekran/releases).
Only a pre-release (`v0.1.0-rc.1`) exists so far, so name it with
`EKRAN_VERSION`; without it the scripts look for the latest stable release.

## Linux and macOS

<!-- readme-check: skip (downloads and installs) -->
```bash
curl -fsSL https://raw.githubusercontent.com/muskec06/ekran/main/install.sh | EKRAN_VERSION=v0.1.0-rc.1 sh
```

Installs `ekran` into `~/.local/bin` (`EKRAN_INSTALL_DIR` changes it) and says
so if that folder is not on your PATH. Needs `curl` or `wget`, and `sha256sum`
or `shasum`.

## Windows

<!-- readme-check: skip (Windows) -->
```powershell
$env:EKRAN_VERSION='v0.1.0-rc.1'; irm https://raw.githubusercontent.com/muskec06/ekran/main/install.ps1 | iex
```

Installs `ekran.exe` into `%LOCALAPPDATA%\Programs\ekran` and adds that folder
to your user PATH (open a new terminal afterwards). ARM64 Windows runs the
x86_64 build.

## What the scripts do

Download one archive and `SHA256SUMS` from the release, check the archive's
SHA-256, unpack, copy the binary. Nothing else is changed. To do the same by
hand, download the archive for your system and `SHA256SUMS`, then:

<!-- readme-check: skip (needs a downloaded archive) -->
```bash
sha256sum --ignore-missing -c SHA256SUMS
```

## Unsigned binaries

The binaries are not code-signed yet. The scripts download without the
browser's quarantine flag, so macOS Gatekeeper and Windows SmartScreen do not
normally stop them. For a file downloaded in a browser on macOS, run
`xattr -d com.apple.quarantine ekran` once; on Windows choose "More info →
Run anyway" if SmartScreen asks.

## Linux requirements

glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36), and X11 or Wayland
for windows. Without a display, `--screenshot` and `--terminal` still work.

## From source

Rust stable (the version in `rust-toolchain.toml`):

<!-- readme-check: skip (builds from the network) -->
```bash
cargo install --locked --git https://github.com/muskec06/ekran ekran
```

With A2UI Express input: add `--features express`.

## Uninstall

Delete the binary (`~/.local/bin/ekran`, or the `%LOCALAPPDATA%\Programs\ekran`
folder and its PATH entry) and remove the MCP server (`claude mcp remove ekran`).
