# MCP 工具集成

CICBYTE 内嵌 MCP（Model Context Protocol）服务器，暴露 9 个工具供 AI 客户端（Cursor / Claude Desktop）查询与安装应用。

## 启动

```bash
# stdio（Claude Desktop / Cursor 标准模式）
cic mcp serve

# HTTP（多客户端 / 调试，默认 127.0.0.1:8217）
cic mcp serve --transport http --port 8217
```

## 工具列表

| 工具 | 说明 |
| --- | --- |
| `list_apps(category?, cached?)` | 列出应用商店全部应用（多源合并） |
| `get_app(id)` | 查看应用 manifest 详情 |
| `sync()` | 同步所有已启用 Registry |
| `list_installed()` | 列出已安装应用及运行状态 |
| `get_installed(id)` | 查看已安装应用运行状态详情 |
| `install_app(id, method?)` | 安装应用（git/cargo/docker） |
| `uninstall_app(id)` | 卸载应用 |
| `start_app(id)` | 启动应用（记 pid/port） |
| `stop_app(id)` | 停止应用 |

所有工具返回 Markdown 文本（AI 友好）；阻塞子进程（install / start）在内部经 `spawn_blocking` 隔离执行。

## Cursor 接入

在 Cursor 的 MCP 配置（`.cursor/mcp.json` 或设置）中添加：

```json
{
  "mcpServers": {
    "cicbyte": {
      "command": "cic",
      "args": ["mcp", "serve"]
    }
  }
}
```

接入后，AI 可通过自然语言操作应用商店：

- 「帮我列出可用的应用」→ `list_apps`
- 「装一个叫 webdemo 的应用」→ `install_app`
- 「现在有哪些应用在运行」→ `list_installed`
- 「启动 webdemo」→ `start_app`

## Claude Desktop 接入

在 Claude Desktop 的 `claude_desktop_config.json` 中添加相同的 `cicbyte` server 配置即可。
