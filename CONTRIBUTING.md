# Contributing to Regio

Thanks for your interest in contributing!

## How to contribute

- **Report bugs**: Open an issue with steps to reproduce, expected vs actual behavior.
- **Suggest features**: Open an issue describing the feature and use case.
- **Submit code**: Fork the repo, create a feature branch, open a pull request.

## Development setup

Install dependencies:

```bash
sudo apt install libgtk-3-dev libdbus-1-dev pkg-config \
  libx11-dev libayatana-appindicator3-dev \
  libleptonica-dev libtesseract-dev tesseract-ocr tesseract-ocr-eng
```

Build:

```bash
cargo build
```

## Code conventions

- Run `cargo fmt` before committing
- No `unwrap()` calls in production code — use `expect("msg")` or proper error handling
- All user-facing strings must use `tr::tr!()` for i18n
- Keep dependencies minimal

## Tests

```bash
cargo test
```

## Translations

1. Copy `po/regio.pot` to `po/<lang>.po`
2. Translate the strings
3. Compile: `msgfmt po/<lang>.po -o data/locale/<lang>/LC_MESSAGES/regio.mo`
4. Update `Cargo.toml` deb assets
5. Update `data/` desktop files and metainfo with localized strings
