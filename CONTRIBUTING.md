# Contributing to Pi Switch

Thank you for helping improve Pi Switch. Please read the
[Code of Conduct](CODE_OF_CONDUCT.md) before participating.

## Development setup

Install Node.js 18+, pnpm 8+, Rust 1.85+, and your platform's
[Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
pnpm install
pnpm dev
```

Before submitting a pull request, run:

```bash
pnpm typecheck
pnpm test:unit
pnpm format:check
cd src-tauri
cargo fmt --check
cargo clippy --all-targets --all-features
cargo test
```

Keep changes focused on Pi and Oh My Pi. User-facing changes must update both
`src/i18n/locales/en.json` and `src/i18n/locales/zh.json`. Do not add back
proxy routing or unrelated client-management features without prior design
discussion.

Report bugs and propose features through
[GitHub Issues](https://github.com/yelinos/cc-switch/issues). Report security
issues privately as described in [SECURITY.md](SECURITY.md).
