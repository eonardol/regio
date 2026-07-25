# Changelog

## [1.0.1] - 2026-07-25

### Fixed
- OCR: Added dynamic fallback for `tessdata` paths to prevent Tesseract engine initialization errors.
- Packaging: Added missing native C library dependencies (`libtesseract`, `libleptonica`) to the `.deb` package with backward compatibility (Mint 21/22).

## [1.0.0] - 2026-07-24

### Added
- System tray icon with context menu (Capture / About / Quit)
- Direct capture mode: `regio --capture` for keyboard shortcut assignment
- Fullscreen region selection overlay with crosshair cursor
- Selection rectangle with semi-transparent mask and blue border
- Toolbar with image preview and Copy / Save / OCR / Cancel buttons
- Copy selected region to clipboard (arboard)
- Save selected region as PNG via file dialog
- OCR via Tesseract (leptess) with scan animation and toast notification
- About dialog with version info
- Internationalization: Italian, Spanish, French, German, Portuguese
- Desktop entries localized in 5 languages
- AppStream metainfo with localized descriptions
- Debian packaging with cargo-deb
- Flatpak manifest
- CI pipeline (GitHub Actions)

### Changed
- Icon: selector style with blue corner handles + letter R
- Tray icon: simplified B&W with R, rendered at 24×24
- Window: non-resizable, centered preview, Utility type hint
- Removed global-hotkey dependency in favor of `--capture` flag

### Fixed
- Toolbar monitor geometry: replaced unsafe pointer dereference with safe accessors
- OCR mutex: replaced unwrap with expect for better error messages
- OCR errors: now displayed as red error toast in the GUI
