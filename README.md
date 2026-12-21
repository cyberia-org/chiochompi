# 🦖 Chio Chompi Ch. 【SVP】 (`@chiochompi`) — Rust + WebAssembly Landing Page

A fast, zero-CDN creator landing page for **Chio Chompi Ch. 【SVP】** ([YouTube `@chiochompi`](https://youtube.com/@chiochompi)), built with **Rust + WebAssembly (`wasm-bindgen`)** under [`cyberia-org`](https://github.com/cyberia-org).

- **Live Site**: https://cyberia-org.github.io/chiochompi/
- **COCOMO II.2000 Web Report**: https://cyberia-org.github.io/chiochompi/cocomo.html
- **COCOMO II.2000 Markdown Report**: [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md)
- **Repository**: https://github.com/cyberia-org/chiochompi

## Architecture

- `crates/chiochompi-core`: Pure-Rust, zero-dependency catalog, search, watchlist duration calculator, channel metadata, and Boss Dino Prompt generator.
- `crates/chiochompi-wasm`: Lightweight `wasm-bindgen` bindings compiled to `wasm32-unknown-unknown` via `wasm-pack`.
- `web/`: Self-contained static HTML5 + CSS3 + ES module frontend (`index.html`, `styles.css`, `app.js`, `cocomo.html`).
- `docs/`: Engineering documentation (`COCOMO-2000-REPORT.md`).

## Local Checks & Build

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
wasm-pack build crates/chiochompi-wasm --release --target web --out-dir ../../web/pkg
```
