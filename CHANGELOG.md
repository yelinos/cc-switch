# Changelog

All notable Pi Switch changes are documented here.

## [0.1.0] - Unreleased

### Added

- Pi and Oh My Pi provider/model management
- Native default-provider switching
- OpenAI Codex OAuth account sync for Pi
- Prompt, skill, profile, session, and Oh My Pi MCP management
- Provider-defined quota scripts
- Local backup plus WebDAV and S3 synchronization
- English and Simplified Chinese user interface
- Windows, macOS, and Linux build targets

### Security and compatibility

- Uses an independent `~/.pi-switch` data namespace
- Does not import or modify CC Switch databases
- Preserves unrelated native Pi/Oh My Pi configuration fields
- Uses atomic writes for native configuration
- Uses manual GitHub Releases downloads; in-app automatic updates are disabled

[0.1.0]: https://github.com/yelinos/cc-switch/releases/tag/v0.1.0
