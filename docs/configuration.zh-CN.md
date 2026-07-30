# 配置说明

## 功能矩阵

| 能力 | Pi | Oh My Pi |
| --- | --- | --- |
| Provider 与模型管理 | 支持 | 支持 |
| 默认 Provider/模型切换 | 支持 | 支持 |
| OpenAI Codex OAuth 同步 | 支持 | 不支持 |
| Prompts | 支持 | 支持 |
| Skills | 支持 | 支持 |
| 会话发现 | 支持 | 支持 |
| MCP 管理 | 不支持 | 支持 |
| Provider 自定义额度查询 | 支持 | 支持 |
| 聚合请求量/成本统计 | 不支持 | 不支持 |
| 本地代理与故障转移 | 不支持 | 不支持 |

## Pi 路径

Pi agent 目录按以下优先级解析：

1. Pi Switch 中保存的目录覆盖
2. `PI_CODING_AGENT_DIR`
3. `~/.pi/agent`

管理的原生文件：

- `models.json`：Provider 定义
- `settings.json`：`defaultProvider` 与 `defaultModel`
- `auth.json`：可选的 `openai-codex` OAuth 凭据
- `sessions/`：会话发现目录，除非被 Pi 配置或环境变量覆盖

## Oh My Pi 路径

默认目录为 `~/.omp/agent`。Pi Switch 也会遵循自身保存的目录覆盖，以及
Oh My Pi 支持的 profile/config 环境变量。

管理的原生文件：

- `models.yml`，或已经存在的 `models.yaml`
- `config.yml`，或已经存在的 `config.yaml`
- `mcp.json`
- `sessions/`，包括 Oh My Pi 支持的 XDG/profile 布局

## Provider 写入行为

每个 Provider 必须有稳定的 Key，并至少包含一个 ID 非空的模型。切换时会：

1. 在原生模型文件中新增或更新该 Provider；
2. 把配置中的第一个模型设为默认模型；
3. 在 Pi Switch 数据库中记录当前选择。

删除 Provider 时也会移除原生条目；如果它正被选中，则清理对应默认字段。
写入使用原子文件替换，并保留无关的顶层字段。

## Pi Switch 数据

Pi Switch 默认把自身状态保存在 `~/.pi-switch`：

- `pi-switch.db`
- `settings.json`
- `backups/`
- `skills/`
- `logs/pi-switch.log`

该命名空间与 CC Switch 相互独立。SQL 导出、云端快照和 Profile 使用
Pi Switch 自己的 Schema，不应导入 CC Switch。
