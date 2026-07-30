# Configuration

## Feature matrix

| Capability | Pi | Oh My Pi |
| --- | --- | --- |
| Provider and model management | Yes | Yes |
| Default provider/model switching | Yes | Yes |
| OpenAI Codex OAuth sync | Yes | No |
| Prompts | Yes | Yes |
| Skills | Yes | Yes |
| Session discovery | Yes | Yes |
| MCP management | No | Yes |
| Provider-defined quota scripts | Yes | Yes |
| Aggregate request/cost analytics | No | No |
| Local proxy or failover | No | No |

## Pi paths

The Pi agent directory resolves in this order:

1. Directory override saved in Pi Switch
2. `PI_CODING_AGENT_DIR`
3. `~/.pi/agent`

Managed native files:

- `models.json`: provider definitions
- `settings.json`: `defaultProvider` and `defaultModel`
- `auth.json`: optional `openai-codex` OAuth credential
- `sessions/`: session discovery, unless Pi config or environment overrides it

## Oh My Pi paths

The default directory is `~/.omp/agent`. Pi Switch also respects its saved
override and Oh My Pi profile/config environment variables.

Managed native files:

- `models.yml` or an existing `models.yaml`
- `config.yml` or an existing `config.yaml`
- `mcp.json`
- `sessions/`, including Oh My Pi's supported XDG/profile layout

## Provider writes

Each provider requires a stable key and at least one model with a non-empty ID.
Switching a provider:

1. inserts or updates that provider in the native model file;
2. selects the first configured model as the default;
3. records the current selection in the Pi Switch database.

Deleting a provider also removes its native entry. If it was selected, Pi
Switch clears the corresponding default fields. Writes use atomic replacement
and preserve unrelated top-level fields.

## Pi Switch data

Pi Switch stores application state under `~/.pi-switch` by default:

- `pi-switch.db`
- `settings.json`
- `backups/`
- `skills/`
- `logs/pi-switch.log`

This namespace is independent from CC Switch. SQL exports, cloud snapshots, and
profiles use the Pi Switch schema and should not be imported into CC Switch.
