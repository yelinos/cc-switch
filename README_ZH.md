# Pi Switch

[English](README.md)

Pi Switch 是一个只面向 [Pi](https://pi.dev) 与
[Oh My Pi](https://omp.sh) 的桌面配置管理器，基于 Tauri 2、React、
TypeScript、Rust 和 SQLite 构建。

## 功能

- 管理 Pi 与 Oh My Pi 的 Provider 和模型列表
- 将 Provider 写入原生配置并切换默认模型
- 使用 OpenAI Codex OAuth 登录，并将选中账号同步到 Pi
- 管理 Prompts、Skills、Profiles 和会话历史
- 管理 Oh My Pi 的 MCP Server
- 执行 Provider 自定义的额度查询脚本
- 从本地会话日志分别查看 Pi 与 Oh My Pi 的 Token 使用统计
- 配置导入导出、本地备份及可选的 WebDAV/S3 同步
- 简体中文和英文界面

Pi Switch 0.1 不运行本地代理。使用统计会按需读取 Pi 与 Oh My Pi 的原生
会话日志，对话正文不会复制到 Pi Switch 数据库。

## 数据安全

Pi Switch 使用独立数据目录，不导入 CC Switch 数据库：

- 数据库：`~/.pi-switch/pi-switch.db`
- 设置：`~/.pi-switch/settings.json`
- 备份：`~/.pi-switch/backups/`
- 托管 Skills：`~/.pi-switch/skills/`

Pi 与 Oh My Pi 的原生配置仍位于 `~/.pi/agent` 和 `~/.omp/agent`。
写入时会保留无关的顶层配置，并采用原子文件替换。两个原生目录均可在设置中覆盖。

## 安装

Pi Switch 0.1 通过
[GitHub Releases](https://github.com/yelinos/cc-switch/releases)
手动下载。建立 Pi Switch 自有签名基础设施之前，应用内自动更新保持关闭。

Windows、macOS 和 Linux 均保留构建目标。只有在对应版本发布说明中标记为
“已验证”的平台，才视为生产级支持。

## 开发

环境要求：

- Node.js 18 或更高版本
- pnpm 8 或更高版本
- Rust 1.85 或更高版本
- 当前平台所需的 [Tauri 2 依赖](https://v2.tauri.app/start/prerequisites/)

```bash
pnpm install
pnpm dev
pnpm typecheck
pnpm test:unit
cd src-tauri && cargo test
```

配置细节和功能矩阵见[项目文档](docs/README.md)。

## License

MIT
