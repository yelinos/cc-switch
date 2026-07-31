# Pi Switch

[简体中文](README_ZH.md)

Pi Switch is a focused desktop configuration manager for
[Pi](https://pi.dev) and [Oh My Pi](https://omp.sh). It is built with Tauri 2,
React, TypeScript, Rust, and SQLite.

## Features

- Manage Pi and Oh My Pi providers and model catalogs
- Add providers to native configuration and switch the default model
- Sign in with OpenAI Codex OAuth and sync the selected account to Pi
- Manage prompts, skills, profiles, and session history
- Manage MCP servers for Oh My Pi
- Run provider-defined quota checks
- View separate Pi and Oh My Pi token usage from local session logs
- Import/export, local backups, and optional WebDAV or S3 sync
- English and Simplified Chinese interface

Pi Switch 0.1 does not run a local proxy. Usage statistics are read on demand
from native Pi and Oh My Pi session logs; conversation content is not copied
into the Pi Switch database.

## Data safety

Pi Switch uses its own data directory and does not import CC Switch databases:

- Database: `~/.pi-switch/pi-switch.db`
- Settings: `~/.pi-switch/settings.json`
- Backups: `~/.pi-switch/backups/`
- Managed skills: `~/.pi-switch/skills/`

Native Pi and Oh My Pi files remain in `~/.pi/agent` and `~/.omp/agent`.
Writes preserve unrelated top-level configuration and use atomic file
replacement. Both native directories can be overridden in Settings.

## Installation

Pi Switch 0.1 uses manual downloads from
[GitHub Releases](https://github.com/yelinos/cc-switch/releases). Automatic
in-app updates are intentionally disabled until Pi Switch has its own signing
infrastructure.

Windows, macOS, and Linux remain build targets. A platform is considered
production-supported only when its release artifact is listed as verified in
the corresponding release notes.

## Development

Requirements:

- Node.js 18 or later
- pnpm 8 or later
- Rust 1.85 or later
- The [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for
  your platform

```bash
pnpm install
pnpm dev
pnpm typecheck
pnpm test:unit
cd src-tauri && cargo test
```

See the [documentation](docs/README.md) for configuration details and the
feature matrix.

## License

MIT
