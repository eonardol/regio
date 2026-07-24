# Regio

![Regio Screenshot](assets/regio-screenshot.png)

A lightweight screenshot tool inspired by the Windows 11 Snipping Tool.
Built specifically for Linux Mint, but it may work on other Desktop Environments (currently untested).
Includes OCR via Tesseract and system tray integration.

## Demo

**Standard Capture**
![Standard Image Copy](assets/regio-copy.gif)

**Text Recognition (OCR)**
![OCR Feature](assets/regio-ocr.gif)

## Features

- **Extremely easy and immediate to use**
- **Optical Character Recognition (OCR)** via Tesseract — select a region, press OCR, text is copied to clipboard
- **Fullscreen overlay** with crosshair cursor for precise region selection
- **Live preview** of the selected area before copying or saving
- **Copy to clipboard or save as PNG** via file dialog
- **Direct capture mode:** `regio --capture` (with single-instance IPC to prevent duplicate processes)
- **System tray integration** with context menu and **Start at login** (autostart) option
- **Minimal GTK3 interface** — no bloated dependencies
- **Localized in 5 languages:** Italiano, Español, Français, Deutsch, Português

## Dependencies

Ubuntu/Debian/Linux Mint:

```bash
sudo apt install libgtk-3-dev libdbus-1-dev pkg-config \
  libx11-dev libayatana-appindicator3-dev \
  libleptonica-dev libtesseract-dev tesseract-ocr tesseract-ocr-eng
```

## Build

```bash
cargo build --release
```

## Install

### Debian package (recommended)

```bash
cargo install cargo-deb
cargo deb
sudo apt install ./target/debian/regio_1.0.0_amd64.deb
```

Then launch **Regio** from the application menu.

> **To uninstall:** `sudo apt remove regio`

### Manual

```bash
sudo install -m755 target/release/regio /usr/local/bin/
sudo install -Dm644 data/io.github.eonardol.regio.desktop /usr/share/applications/
sudo install -Dm644 data/io.github.eonardol.regio.capture.desktop /usr/share/applications/
sudo install -Dm644 data/icons/io.github.eonardol.regio.svg /usr/share/icons/hicolor/scalable/apps/
sudo install -Dm644 data/icons/io.github.eonardol.regio.png /usr/share/icons/hicolor/64x64/apps/
sudo install -Dm644 data/io.github.eonardol.regio.metainfo.xml /usr/share/metainfo/
for lang in it es fr de pt; do \
  sudo install -Dm644 "data/locale/$lang/LC_MESSAGES/regio.mo" "/usr/share/locale/$lang/LC_MESSAGES/regio.mo"; \
done
sudo update-icon-caches /usr/share/icons/hicolor/
```

## Usage

### Tray mode

```bash
regio
```

Launches Regio in the system tray. Click **Capture screenshot** from the tray menu to capture a region.

### Direct capture mode

```bash
regio --capture
```

Captures a region immediately. If Regio is already running in the background, this command safely signals the existing instance via IPC instead of launching a duplicate process. Assign this to a system keyboard shortcut:

**Linux Mint / Cinnamon:** System Settings → Keyboard → Shortcuts → Custom Shortcuts → Add custom shortcut. Set command to `regio --capture` and choose any key combination.

**GNOME:** Settings → Keyboard → View and Customize Shortcuts → Custom Shortcuts.

**Other DEs:** Use your desktop environment's keyboard shortcut configuration tool.

### Quick start

1. **Launch** Regio (tray mode or `--capture`)
2. **Click and drag** to select a region on screen
3. **Release** — a toolbar appears with the selected image
4. Choose **Copy** (clipboard), **Save** (file dialog), **OCR** (text recognition), or **Cancel**

## Internationalization

Regio uses gettext for translations. The UI automatically adapts to your system language
(currently supports Italian, Spanish, French, German, Portuguese). Locale files are included
in the `.deb` package.

### Adding a new language

1. Copy `po/regio.pot` to `po/<lang>.po`
2. Translate the strings
3. Compile: `msgfmt po/<lang>.po -o data/locale/<lang>/LC_MESSAGES/regio.mo`
4. Update `Cargo.toml` deb assets to include the new locale
5. Update `data/` desktop files and `data/io.github.eonardol.regio.metainfo.xml` with localized strings

## License

GPL-3.0-only

## Open Source Credits

Regio stands on the shoulders of these open-source projects:

| Project | License | Used for |
|---------|---------|----------|
| [Rust](https://www.rust-lang.org/) | MIT / Apache 2.0 | Programming language |
| [GTK3](https://www.gtk.org/) | LGPL-2.1+ | UI toolkit |
| [Tesseract OCR](https://github.com/tesseract-ocr/tesseract) | Apache 2.0 | Text recognition engine |
| [Leptonica](http://www.leptonica.com/) | BSD-2 | Image processing (Tesseract dependency) |
| [tray-icon](https://crates.io/crates/tray-icon) | MIT | System tray icon |
| [screenshots](https://crates.io/crates/screenshots) | MIT | Screen capture |
| [arboard](https://crates.io/crates/arboard) | MIT / Apache 2.0 | Clipboard access |
| [gtk3-rs](https://gtk-rs.org/) | MIT / Apache 2.0 | Rust GTK3 bindings |
| [image](https://crates.io/crates/image) | MIT / Apache 2.0 | Image manipulation |
| [DeepSeek V4 Flash](https://deepseek.com/) | — | AI-assisted code generation |

Built with [DeepSeek V4 Flash](https://deepseek.com/) via [OpenCode](https://opencode.ai/).
