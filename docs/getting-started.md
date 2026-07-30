# Getting started

## Install

Pi Switch 0.1 uses manual packages from
[GitHub Releases](https://github.com/yelinos/cc-switch/releases). Download an
artifact marked as verified for your operating system in that release's notes.

Automatic in-app updates are disabled in 0.1. Install a newer release manually
when one becomes available.

## First run

1. Start Pi or Oh My Pi once so its native agent directory exists.
2. Open Pi Switch and select **Pi** or **Oh My Pi**.
3. Add a provider from a preset or enter a custom API protocol, endpoint, key,
   and at least one model.
4. Choose whether to add the provider to the native configuration immediately.
5. Select **Switch** to write the provider and make its first model the default.

Pi Switch writes only the selected provider and default-model fields. Unknown
top-level fields in the native files are retained.

## Optional features

- Open **Settings → Authentication** to sign in with OpenAI Codex OAuth. The
  selected account is written only to Pi's `auth.json`.
- Open **MCP** while Oh My Pi is active to manage `mcp.json`.
- Use **Prompts**, **Skills**, **Profiles**, and **Sessions** for the shared
  workflow tools.
- Configure local backups or WebDAV/S3 sync under **Settings → Advanced**.

## Troubleshooting

- Confirm the native directory in **Settings → Advanced → Configuration
  directories**.
- Check `~/.pi-switch/logs/pi-switch.log`.
- Back up `~/.pi-switch/pi-switch.db` before downgrading or replacing builds.
- Remove credentials before attaching logs or configuration to an issue.
