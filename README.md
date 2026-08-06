# Mimer — MIME Type Manager

A desktop GUI for managing MIME type associations and setting default applications on Linux. Built with Rust and [egui](https://github.com/emilk/egui).

## What it does

Mimer lets you see which applications support which file types and change what opens them by default. It reads your installed applications and MIME database directly from the system, so everything you see reflects what's actually on your machine.

- **Browse file type groups** — Images, Audio, Video, Office, Archives, Web, and Text & Code — and see the current default app for each type at a glance.
- **Set a default app for a whole group** — e.g. point every video type at VLC with one pick from a dropdown.
- **Advanced mode** — search all installed applications (by name, MIME type, or extension), inspect every MIME type each one supports, and set defaults per type.
- **Associate any type with any app** — search the full MIME database and set a handler even if the app doesn't advertise support for it.
- **Search** — filter apps by name, MIME type, or file extension.

Changes are written to the standard Freedesktop `mimeapps.list` file (`~/.config/mimeapps.list` by default), the same file used by most Linux desktops, so your settings take effect system-wide.

## Two views

| View | Purpose |
| --- | --- |
| **Simple** | Pick a file type group (Images, Audio, ...) and manage the default app for its popular types, or all at once. |
| **Advanced** | Pick an app and manage every MIME type it supports, or search the MIME database to associate it with anything. |

## Building

Requires Rust (edition 2024).

```sh
cargo build --release
```

The binary will be at `target/release/mimer`.

## Running

```sh
cargo run
```

## Dependencies

- **Linux / XDG** — reads MIME data from `/usr/share/mime`, `/usr/local/share/mime`, and `~/.local/share/mime`, and `.desktop` files from the standard application directories.
- **Icon themes** — application icons are resolved from your current icon theme (detected via `gsettings` or GTK settings), falling back to `hicolor`.
- System libraries for windowing and rendering (via `eframe`/`wgpu`).

## Disclaimer

Early-stage software — the "working beta" of a personal project. It works on the author's machine; if something's missing or broken on yours, a pull request or issue is welcome.
