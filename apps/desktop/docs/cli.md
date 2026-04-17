# CLI 命令

`cic` 是 CICBYTE 的命令行入口，所有命令支持 `--json` 输出（脚本 / AI 友好）。

## 应用商店

| 命令 | 说明 |
| --- | --- |
| `cic sync` | 同步所有已启用 Registry |
| `cic apps [--category <c>] [--cached]` | 列出应用商店应用 |
| `cic info <id>` | 查看应用 manifest |
| `cic scan <path> [--output <f>] [--json]` | 扫描项目生成 manifest 草稿 |

## 安装管理

| 命令 | 说明 |
| --- | --- |
| `cic install <id> [--method git/cargo/docker]` | 安装应用 |
| `cic installed` | 列出已安装应用 |
| `cic update <id>` | 更新已安装应用 |
| `cic uninstall <id>` | 卸载应用 |

## 进程管理

| 命令 | 说明 |
| --- | --- |
| `cic start <id>` | 启动应用（记 pid/port） |
| `cic stop <id>` | 停止应用 |
| `cic status <id>` | 查看运行状态 |

## Registry 源管理

| 命令 | 说明 |
| --- | --- |
| `cic registry add <name> <url> [--priority N]` | 添加 Registry |
| `cic registry list` | 列出 Registry |
| `cic registry enable <name>` | 启用 Registry |
| `cic registry disable <name>` | 禁用 Registry |
| `cic registry remove <name>` | 删除 Registry |

## 服务

| 命令 | 说明 |
| --- | --- |
| `cic mcp serve [--transport stdio/http]` | 启动 MCP 服务器 |
| `cic api serve [--port 8318]` | 启动 REST API 服务器 |
