# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.8] - 2026-12-15

### Security

- Updated `serde_json` to 1.0.157 and `url` to 2.5.9 to fix four vulnerabilities
  in JSON deserialization and URL handling.

## [0.2.9–0.3.7]

### Added

- The editor's Output menu can copy the finished screenshot as a compressed JPEG
  using the configured JPEG quality while keeping the editor open.
- `Ctrl+Shift+C` copies the edited screenshot to the clipboard and exits; the
  Copy & Exit button advertises the shortcut in its tooltip.

### Fixed

- The release installer now defaults to the official `lemon956/ashot`
  repository, so the one-line README commands work without configuration.

### Changed

- Distribution now uses native RPM and DEB packages only; the Flatpak manifest,
  installer, runtime branches, CI job, and release artifacts have been removed.
- The sidebar setting controls now follow the active tool: color, stroke/effect
  strength, and text controls grey out when the current tool doesn't use them
  (the eyedropper stays available, and the Select tool keeps everything enabled).
- The hover size-preview ring now also appears for the Mosaic brush, sized to its
  actual stroke footprint, so the cursor reflects the current effect size.
- The Mosaic tool is now a brush: paint over an area and it pixelates along the
  stroke in real time, instead of dragging out a rectangle.
- The highlighter (Marker) is redesigned as a clean flat translucent band with a
  soft animated gloss sweeping along it; the band matches the exported result
  exactly while the gloss is a canvas-only decoration.
- Selecting an annotation no longer draws a selection box or handles; selection
  stays functional (move, delete, recolour) and sizing moves to the sidebar.
- The number/counter size control now previews the complete badge, scales both
  the outer circle and its number, and auto-fits multi-digit values; changing
  the size updates the selected badge as well as newly created badges.
- The editor canvas now shows the real export result for every tool: committed
  annotations are painted from the rendered document, so Mosaic, Blur, Counter,
  and Marker look exactly like the saved image (WYSIWYG).
- Mosaic and Blur draft previews now render the real effect while you drag,
  instead of a placeholder pattern.
- Pin-window zooming is throttled so continuous scroll no longer stutters
  (the resize/relayout is coalesced and the window is re-asserted on top only
  after zooming settles).

## [0.2.8]

### Fixed

- Avoid a potential integer division-by-zero in the mosaic/pixelate region.

### Changed

- Pin the CI Rust toolchain so the `cargo clippy -D warnings` and `cargo fmt`
  gate is deterministic; toolchain upgrades are now deliberate instead of
  breaking CI on every new stable release.
- Dependabot ignores semver-major cargo updates: the GTK4/GLib stack is pinned
  and breaks when those crates are bumped in isolation.

## [0.2.7]

### Added

- Export screenshots as PNG, JPEG, or WebP, with a format picker in the save
  dialog and a configurable default format and JPEG quality.
- The color picker copies the sampled color's hex to the clipboard, and OCR
  copies the recognized text automatically.
- Drag on empty canvas to pan the viewport while the Select tool is active.
- Project docs: `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`, and a
  Dependabot configuration.

### Changed

- Saving no longer overwrites an existing file: a ` (n)` suffix is added when
  the target name is already taken.
- Faster blur: the region blur uses a separable, prefix-sum box blur
  (independent of radius) and no longer clones the whole image for blur/mosaic.
- CI now enforces `cargo fmt --check`, `cargo clippy -D warnings`, and a
  `cargo audit` dependency security pass.

## [0.2.6]

### Added

- High-quality zoom cache, unified zoom controls, and editor keyboard shortcuts.

## [0.2.5]

### Added

- One-line release installer for native RPM/DEB packages from GitHub Releases.

## [0.2.4]

### Added

- GNOME Shell pin extension and distribution packaging (RPM/DEB/Flatpak).

## [0.1.0]

### Added

- Rust workspace with `ashot-core`, `ashot-ipc`, `ashot-capture`, `ashot-cli`,
  and `ashot-app`.
- Portal-first native screenshot capture (area, screen, window).
- GTK/libadwaita editor with text, line, arrow, brush, rectangle, ellipse,
  marker, mosaic, blur, counter, filled-box, color-picker, and OCR tools.
- Undo/redo history, clipboard copy, save-to-file, and pin-on-top actions.
- XDG config handling with a graphical preferences window.
- Flameshot-style CLI surface (`gui`, `full`, `screen`, `launcher`, `config`).
- OCR via local Tesseract with an optional OCR.space online backend.

[Unreleased]: https://github.com/lemon956/ashot/compare/v0.3.8...HEAD
[0.3.8]: https://github.com/lemon956/ashot/compare/v0.3.7...v0.3.8
[0.2.9–0.3.7]: https://github.com/lemon956/ashot/compare/v0.2.8...v0.3.7
[0.2.8]: https://github.com/lemon956/ashot/compare/v0.2.7...v0.2.8
[0.2.7]: https://github.com/lemon956/ashot/compare/v0.2.6...v0.2.7
[0.2.6]: https://github.com/lemon956/ashot/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/lemon956/ashot/compare/v0.2.4...v0.2.5
[0.2.4]: https://github.com/lemon956/ashot/compare/v0.1.0...v0.2.4
[0.1.0]: https://github.com/lemon956/ashot/releases/tag/v0.1.0
