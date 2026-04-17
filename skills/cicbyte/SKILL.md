---
name: cicbyte-cli
description: 通过 `cic` 命令行管理 CICBYTE 应用市场——同步 Registry、安装/更新/卸载应用、启停应用进程。当用户想要「同步应用源」「安装某个应用」「启动/停止已装应用」「查看应用详情或 manifest」「扫描项目生成 manifest 草稿」「管理 Registry 源」时使用——提到 "CICBYTE"、"cic 命令"、"应用商店"、"注册中心"、"装一下这个应用"、"启动/停止应用"、"cic sync/install/start" 时触发。所有命令支持 `--json` 输出，适合脚本与 AI 工作流程序化读写。
---

# CICBYTE CLI（`cic`）

`cic` 是 CICBYTE 的命令行工具——协议驱动的个人开发项目应用市场。核心是三件事：**同步**（拉取 Registry）、**安装**（git / cargo / docker）、**运行**（托管进程 + 日志 + 端口）。所有命令支持 `--json`，天然适合脚本与 AI 工作流。

## 何时使用

- 用户说「同步一下应用源」「装一下这个应用」「启动/停止某应用」
- 用户想查看应用商店里有哪些应用、某应用的 manifest 详情
- 用户要扫描一个本地项目目录、生成 manifest 草稿
- 用户要管理 Registry 源（添加 / 启用 / 调整优先级）
- 你需要程序化查询已安装应用、运行状态，或触发安装/启停
- 自动化脚本需要结构化读写应用数据

## 找到 cic 二进制

CLI 可执行文件名为 `cic`。如果不在 PATH：

- 从源码构建：`cargo build --release -p cic`（产出 `target/release/cic`）
- 或安装：`cargo install --path apps/cli`

确认可用：`cic --version`。

## 命令一览

所有命令支持全局 `--json`（输出结构化 JSON，而非彩色人类可读文本）。

### Registry 源管理

```bash
cic registry add <name> <index-url> [--priority N]   # 添加一个 Registry 源
cic registry list                                     # 列出已配置源
cic registry remove <name>                            # 删除源
cic registry enable <name>                            # 启用 / 禁用源
```

Registry 是静态托管的 `index.yaml`（GitHub raw / 对象存储 / 自建静态站均可）。多源按 `priority` 降序合并、同 id 高优先级覆盖。

### 同步与浏览

```bash
cic sync                    # 同步全部启用的 Registry（拉 index + 增量缓存 manifest）
cic apps [--json]           # 列出应用商店全部应用（多源合并去重）
cic info <id> [--json]      # 查看某应用的 manifest（install / runtime / deploy / docs）
```

`sync` 是增量的：仅当某应用 `version` 变化时才重新拉取其 manifest，离线时读本地 `store/` 缓存。

### 安装 / 更新 / 卸载

```bash
cic install <id> [--method git|cargo|docker]    # 安装；不指定 method 取 manifest 首个
cic update <id>                                  # 更新（git pull / cargo install --force / docker pull）
cic uninstall <id>                               # 卸载（删目录 + 删记录）
cic installed [--json]                           # 列出已安装应用
```

- **git**：clone 到 `data/installed/{category}/{id}/`，目录已存在且非空则跳过（幂等）
- **cargo**：`cargo install`（全局 bin，无本地目录）
- **docker**：`docker pull`（镜像，无本地目录）

### 进程管理

```bash
cic start <id>        # 启动：执行 runtime.command，记 pid/port，日志 tee 到 logs/{id}.log
cic status <id>       # 查看运行状态（status / pid / port / 日志路径）
cic stop <id>         # 停止：按 pid 跨平台 kill（taskkill / kill）
```

- 启动前做端口冲突预检（`runtime.ports` 被占用则报错）
- 子进程 detach，父进程退出后继续存活；日志在 `data/logs/{id}.log`

### 项目扫描

```bash
cic scan <dir> [--output <path>] [--json]    # 启发式推断 manifest 草稿
```

扫描 `package.json` / `Cargo.toml` / git remote / Dockerfile，推断 id / name / version / install / runtime / category。草稿由用户审阅后修正。

### 备份 / 恢复

```bash
cic backup --output <path>     # 导出 data/ 为 zip 或目录快照
cic restore <path>             # 从备份恢复（覆盖当前 data/）
```

### MCP 服务器

```bash
cic mcp serve                              # stdio 模式（默认，供 Claude Desktop / Cursor）
cic mcp serve --transport http --port 8217 # HTTP 模式（多客户端 / 调试）
```

## MCP 集成（AI 工具）

CICBYTE 内嵌 MCP 服务器，暴露 **9 个工具**供 AI 客户端检索与操作：

| 工具 | 说明 |
|:--|:--|
| `list_apps` | 列出应用（可按 `category` / `cached_only` 过滤） |
| `get_app` | 查看应用 manifest |
| `sync` | 同步全部 Registry |
| `list_installed` / `get_installed` | 已安装应用查询 |
| `install` / `uninstall` | 安装 / 卸载 |
| `start` / `stop` | 启动 / 停止应用 |

配置示例（Claude Desktop / Cursor）：

```jsonc
{
  "mcpServers": {
    "cicbyte": { "command": "cic", "args": ["mcp", "serve"] }
  }
}
```

## Registry 协议（YAML）

**index.yaml**（应用索引）：

```yaml
version: v1
apps:
  - id: webdemo
    name: Web Demo
    category: web
    version: "1.0.0"
```

**app manifest（`apps/<id>.yaml`）**：

```yaml
schema: v1
id: webdemo
name: Web Demo
version: "1.0.0"
category: web
install:
  - git: { url: "https://github.com/user/webdemo" }
  - cargo: { crate_name: "webdemo" }
runtime:
  command: npm run dev
  ports: ["3000"]
  env:
    - key: NODE_ENV
      default: development
```

manifest 字段：`install`（git / cargo / docker，可多方式）、`runtime`（command / ports / env）、`deploy`、`docs`、`metadata`、`changelog`、`tags`。用 `cic scan <dir>` 可为本地项目自动生成草稿。

## 数据位置

```
~/.cicbyte/byte-app/                ← app 根目录（CICBYTE_HOME 环境变量可覆盖）
├── config/config.toml              ← data_dir / API Key
└── data/
    ├── db/cicbyte.db             ← SQLite（registries + installed_apps）
    ├── store/                      ← Registry 缓存（index + manifest）
    ├── installed/{category}/{id}/  ← git 安装的应用
    └── logs/{id}.log               ← 应用运行日志
```

## 输出约定

- 人类可读输出走 stdout，带 ANSI 颜色
- 日志（tracing）走 stderr，绝不污染 stdout（MCP stdio 模式依赖此约定）
- `--json` 切换为结构化 JSON 输出（错误也是 JSON 可解析）
