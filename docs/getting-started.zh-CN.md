# 快速开始

## 安装

Pi Switch 0.1 通过
[GitHub Releases](https://github.com/yelinos/cc-switch/releases)
提供手动安装包。请根据对应版本的发布说明，下载已标记“已验证”的平台构建。

0.1 版本不启用应用内自动更新。新版本发布后需要手动下载安装。

## 首次使用

1. 至少启动一次 Pi 或 Oh My Pi，确保原生 agent 目录已经创建。
2. 打开 Pi Switch，选择 **Pi** 或 **Oh My Pi**。
3. 从预设添加 Provider，或者填写自定义 API 协议、端点、密钥和至少一个模型。
4. 选择是否立即把 Provider 加入原生配置。
5. 点击切换，将 Provider 写入配置，并把它的第一个模型设为默认模型。

Pi Switch 只写入选中的 Provider 和默认模型字段，原生文件中的未知顶层字段会保留。

## 可选功能

- 在 **设置 → 认证** 中登录 OpenAI Codex OAuth。选中的账号只会写入 Pi 的
  `auth.json`。
- 激活 Oh My Pi 后进入 **MCP**，管理 `mcp.json`。
- 使用 **Prompts**、**Skills**、**Profiles** 和 **Sessions** 管理工作流。
- 在 **设置 → 高级** 中配置本地备份或 WebDAV/S3 同步。

## 故障排查

- 在 **设置 → 高级 → 配置目录** 中确认原生目录。
- 查看 `~/.pi-switch/logs/pi-switch.log`。
- 降级或更换构建之前备份 `~/.pi-switch/pi-switch.db`。
- 提交日志或配置前移除所有凭据。
