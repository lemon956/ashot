# aShot

`aShot` is a Linux screenshot workflow inspired by Flameshot. It uses the system screenshot portal to capture images, then opens a GTK/libadwaita editor window for annotation, export, copy, and pin actions.

## Current Status

This repository contains:

- A Rust workspace with `ashot-core`, `ashot-ipc`, `ashot-capture`, `ashot-cli`, and `ashot-app`
- XDG config handling and default save-path persistence
- DBus contracts for screenshot, settings, editor, and pin-window actions
- A portal-first native capture crate
- A Flameshot-style CLI surface
- A GTK/libadwaita editor shell under the `gtk-ui` feature
- A GNOME 50 Shell extension for reliable pinned-window stacking on Wayland
- Core annotation/export logic for text, line, arrow, brush, rectangle, ellipse, marker, mosaic, blur, counter, filled-box, and OCR tools

## Workspace Layout

- `ashot-core`: config, annotation model, export renderer, undo/redo history
- `ashot-ipc`: DBus constants, proxy definitions, wire-safe outcomes
- `ashot-capture`: portal-first system screenshot wrapper
- `ashot-cli`: `ashot gui`, `ashot full`, `ashot screen`, `ashot launcher`, `ashot config`
- `ashot-app`: DBus service host plus GTK/libadwaita launcher/editor/pin/settings windows
- `gnome-shell/extensions/ashot-pin@io.github.ashot`: background GNOME Shell extension that keeps tagged pin windows above other windows

## Build

Core and CLI crates can be checked with:

```bash
cargo check
cargo test -p ashot-core
cargo test -p ashot-cli
```

For local GUI development, build the workspace from the repository root. This builds both the CLI
and the GTK app service that the CLI launches:

```bash
cargo build
./target/debug/ashot-cli gui
```

This requires system development packages for `gtk4` and `libadwaita-1`.

## Release Package Types

GitHub Releases publish several package types. They install different parts of
aShot:

| Package | Installs | Best for | Pin always-on-top |
| --- | --- | --- | --- |
| `ashot_*_amd64.deb` / `ashot-*.x86_64.rpm` | Native app and CLI | Debian/Fedora-style native install without GNOME integration | Not by itself |
| `ashot-gnome-shell-extension_*_all.deb` / `ashot-gnome-shell-extension-*.noarch.rpm` | GNOME Shell extension only | Adding reliable pinning to an existing native app install | Yes, after enabling the extension |
| `ashot-pin@io.github.ashot.shell-extension.zip` | GNOME Shell extension bundle only | Manual extension install | Yes, after enabling the extension |
| `install.sh` | Downloads and installs the native app package plus the extension package | One-line native install from GitHub Releases | Yes |

The `ashot-gnome-shell-extension` package does not install the screenshot app.
It only installs the GNOME Shell code that detects `ashot-pin` windows and asks
Mutter to keep them above other windows. Install it together with the `ashot`
app package when you want reliable GNOME 50 pin-window behavior.

One-line native install from GitHub Releases:

```bash
# Auto-detect RPM or DEB package manager
curl -fsSL https://github.com/owner/ashot/releases/latest/download/install.sh | sh

# Force RPM
curl -fsSL https://github.com/owner/ashot/releases/latest/download/install.sh | sh -s -- rpm

# Force DEB
curl -fsSL https://github.com/owner/ashot/releases/latest/download/install.sh | sh -s -- deb
```

Native package examples when you already downloaded the release assets:

```bash
# Debian/Ubuntu style, app only
sudo apt install ./ashot_0.1.0_amd64.deb

# Debian/Ubuntu style, app + GNOME extension
sudo apt install ./ashot_0.1.0_amd64.deb \
  ./ashot-gnome-shell-extension_0.1.0_all.deb

# Fedora/RHEL style, app + GNOME extension
sudo dnf install ./ashot-0.1.0-1.x86_64.rpm \
  ./ashot-gnome-shell-extension-0.1.0-1.noarch.rpm
```

GNOME Shell extensions are enabled per user, so native extension packages still
need this user-level step:

```bash
gnome-extensions enable ashot-pin@io.github.ashot
```

When running the installer directly from a checkout instead of the release
asset, provide the repository and optionally the release tag:

```bash
# RPM distributions
ASHOT_REPO=owner/ashot ASHOT_VERSION=v0.1.0 ./scripts/install-release-packages.sh rpm

# Debian/Ubuntu distributions
ASHOT_REPO=owner/ashot ASHOT_VERSION=v0.1.0 ./scripts/install-release-packages.sh deb
```

## GNOME 50 Pin Windows

GNOME Wayland does not let a normal GTK application force a global always-on-top
state by itself. aShot uses a small GNOME Shell extension for reliable pinning:

1. aShot starts pin windows through `gnome-service-client -t ashot-pin`.
2. The extension matches windows with the `ashot-pin` tag.
3. The extension calls Mutter's `Meta.Window.make_above()` and keeps the window
   on all workspaces.

Install and enable the user-level extension after installing the app:

```bash
./scripts/install-gnome-extension.sh
```

The GNOME Shell extension is packaged separately because extensions are enabled
per user. Install both native packages when GNOME pin-window integration is
required:

- `ashot`: the Rust/GTK application and CLI
- `ashot-gnome-shell-extension`: the GNOME Shell extension

## OCR

The editor includes an OCR region tool. By default it uses the local `tesseract`
command and does not upload screenshots. Open `ashot config`, search for the OCR
language you need, and copy the suggested Tesseract language package or full
install command for your Linux distribution.

OCR.space can be enabled as an optional online backend in settings. That backend
uploads the selected OCR region and requires an API key.

## CLI

```bash
ashot gui
ashot gui --path ~/Pictures/Screenshots --clipboard --pin
ashot full --delay 500 --path ~/Pictures/Screenshots
ashot screen --raw > screenshot.png
ashot launcher
ashot config
```

Recommended Linux shortcut command:

```bash
ashot gui
```

## Design Notes

- `ashot gui` uses the system screenshot portal for region selection and opens the GTK editor with the captured image.
- `ashot full` and `ashot screen` use the same portal-first backend for fullscreen capture.
- Reliable GNOME 50 Wayland pin-window stacking uses the `ashot-pin` GNOME Shell extension.
- Upload and tray behavior are intentionally out of scope for this migration pass.
