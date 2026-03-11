# markd-rs

A desktop Markdown reader built with Rust + Tauri + Svelte.

## Features

- Browse markdown collections (including nested folders)
- Open individual markdown files
- Recents and bookmarks (with bookmark folders)
- Search across markdown content
- Tag/label extraction and filtering
- Auto-refresh when files change (plus manual refresh)
- Extensions toggle panel:
  - Mermaid
  - Math (KaTeX)
  - Tables
  - Code highlighting
  - Floating table of contents
- Mermaid tools:
  - Zoom
  - Copy code/SVG
  - Download PNG/SVG

## Tech Stack

- Backend: Rust (`src-tauri`)
- UI: Svelte + TypeScript + Tailwind (`src`)
- Desktop shell: Tauri v1

## Local App Data

App state is stored in:

- `~/.markd-rs`

This includes collections, recents, bookmarks, label rules, and app settings.

## Development

From project root:

```bash
npm install
cargo tauri dev
```

Alternative:

```bash
npm run tauri:dev
```

## Build

Intel/mac default build:

```bash
npm run tauri:build
```

Universal macOS build (Apple Silicon + Intel):

```bash
rustup target add aarch64-apple-darwin
npm run tauri:build:mac-universal
```

## Build Outputs

Typical output locations:

- App bundle:
  - `src-tauri/target/universal-apple-darwin/release/bundle/macos/markd-rs.app`
- DMG package:
  - `src-tauri/target/universal-apple-darwin/release/bundle/dmg/markd-rs_0.1.0_universal.dmg`
- Standalone binary:
  - `src-tauri/target/universal-apple-darwin/release/markd-rs`

Zip the standalone binary for release assets:

```bash
ditto -c -k --sequesterRsrc --keepParent \
  src-tauri/target/universal-apple-darwin/release/markd-rs \
  markd-rs_0.1.0_universal_bin.zip
```

## Release

Push branch and tag:

```bash
git push -u origin main
git push origin v0.1.0
```

Then create a GitHub release for `v0.1.0` and upload:

- `markd-rs_0.1.0_universal.dmg`
- `markd-rs_0.1.0_universal_bin.zip` (optional)

## Homebrew (Optional)

For a GUI desktop app, Homebrew cask is recommended (`.dmg`).

If publishing a binary formula, host the release zip, compute SHA256, and create a custom tap with `Formula/markd-rs.rb`.
