# Regio: Multi-Distro Packaging Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Supportare Mint (Ubuntu 22.04) e Ubuntu 24.04+ con un unico codebase, generando .deb e .tar.gz corretti per ogni distro via CI.

**Architecture:** Sostituire le dipendenze hardcoded di `cargo deb` con `$auto` (che usa `dpkg-shlibdeps` per rilevare le librerie linkate), e aggiungere un workflow GitHub Actions con matrix build per produrre artefatti per ogni piattaforma.

**Tech Stack:** Rust, cargo-deb, GitHub Actions, dpkg-shlibdeps

---

### Task 1: Aggiornare Cargo.toml con `$auto`

**Files:**
- Modify: `Cargo.toml:20`

Sostituire la riga `depends` con `$auto`.

- [ ] **Edit: Cargo.toml**

```toml
depends = "$auto, tesseract-ocr-eng"
```

### Task 2: Creare CI workflow

**Files:**
- Create: `.github/workflows/release.yml`

Workflow che su push di tag `v*` builda su matrix ubuntu-22.04 e ubuntu-24.04, produce .deb e .tar.gz, e allega alla release.

- [ ] **Create: `.github/workflows/release.yml`**

```yaml
name: Release
on:
  push:
    tags: ['v*']

jobs:
  build:
    strategy:
      matrix:
        os: [ubuntu-22.04, ubuntu-24.04]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: actions-rust-lang/setup-rust-toolchain@v1

      - name: Install dependencies
        run: sudo apt-get update && sudo apt-get install -y
          libleptonica-dev libtesseract-dev tesseract-ocr tesseract-ocr-eng
          libgtk-3-dev libx11-dev libdbus-1-dev libayatana-appindicator3-dev
          clang libclang-dev pkg-config dpkg-dev

      - name: Build
        run: cargo build --release

      - name: Package .tar.gz
        run: |
          tar czf regio-${{ matrix.os }}-x86_64.tar.gz -C target/release regio

      - name: Package .deb
        run: |
          cargo install cargo-deb
          cargo deb
          mv target/debian/regio_*.deb regio-${{ matrix.os }}-amd64.deb

      - name: Upload to Release
        uses: softprops/action-gh-release@v2
        with:
          files: |
            regio-*.tar.gz
            regio-*.deb
```

### Task 3: Aggiornare README

**Files:**
- Modify: `README.md:45-72`

Sostituire la sezione Install con le nuove istruzioni.

- [ ] **Edit: README.md**

### Task 4: Aggiornare CHANGELOG

**Files:**
- Modify: `CHANGELOG.md`

Aggiungere entry in cima.

- [ ] **Edit: CHANGELOG.md**
