# Regio

A lightweight screenshot tool for Linux Mint inspired by the Windows 11 Snipping Tool.

## Features

- System tray icon with context menu
- Global hotkey: Shift+F12
- Fullscreen overlay with crosshair cursor for region selection
- Live preview of selected area before saving
- Copy to clipboard or save as PNG via file dialog
- Minimal GTK3 interface — no bloated dependencies

## Dependencies

Ubuntu/Debian/Linux Mint:

```bash
sudo apt install libgtk-3-dev libdbus-1-dev pkg-config \
  libx11-dev libxdo-dev libayatana-appindicator3-dev
```

## Build

```bash
cargo build --release
```

## Install

### Debian package (recommended)

```bash
# Install cargo-deb first
cargo install cargo-deb
# Build the .deb
cargo deb
# Install
sudo apt install ./target/debian/regio_1.0.0_amd64.deb
```

Then launch **Regio** from the application menu.

> **To uninstall:** `sudo apt remove regio`

### Manual

```bash
sudo install -m755 target/release/regio /usr/local/bin/
sudo install -Dm644 data/io.github.eonardol.regio.desktop /usr/share/applications/
sudo install -Dm644 data/icons/io.github.eonardol.regio.svg /usr/share/icons/hicolor/scalable/apps/
```

### Flatpak

```bash
flatpak-builder build-dir flatpak/io.github.eonardol.regio.yml
flatpak build-export repo build-dir
flatpak install --user repo io.github.eonardol.regio
```

## Quick start

1. Launch Regio — it sits in the system tray
2. Press **Shift+F12** (or click "Cattura screenshot" in the tray menu)
3. Click and drag to select a region on screen
4. Release — a toolbar appears with the selected image
5. Choose **Copia** (clipboard), **Salva** (file dialog), or **Annulla**

## Build deb

```bash
cargo deb
```

The `.deb` will be in `target/debian/`.

## Internationalization

Regio uses gettext for translations. If your system language is Italian, the UI will
automatically show Italian text when the `.mo` file is installed (included in the .deb).

### Adding a new language

1. Copy `po/regio.pot` to `po/<lang>.po`
2. Translate the strings
3. Rebuild: `cargo build` compiles `.po` → `.mo` automatically
4. Update `Cargo.toml` deb assets to include the new locale

## License

GPL-3.0-only
