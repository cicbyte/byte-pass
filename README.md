# CICBYTE

> 协议驱动的个人开发项目应用市场——用一套 YAML 协议（Registry + manifest）描述你的全部项目，一键**同步、安装、运行**，桌面端 / CLI / MCP 三端共用同一份数据。

> **中文** | [English](README.en.md)

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Version](https://img.shields.io/badge/version-0.1.0-blue.svg)](https://github.com/cicbyte/byte-app)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-v2-orange.svg)](https://tauri.app/)
[![Vue](https://img.shields.io/badge/Vue-3-42b883.svg)](https://vuejs.org/)
[![一键安装](https://img.shields.io/badge/cicbyte-一键安装-blue.svg)](#一键安装协议cicbyteinstall)

## 目录

- [它解决什么](#它解决什么)
- [功能特性](#功能特性)
- [快速开始](#快速开始)
- [一键安装协议](#一键安装协议cicbyteinstall)
- [CLI 用法](#cli-用法)
- [AI 集成（MCP）](#ai-集成mcp)
- [Registry 协议（YAML）](#registry-协议yaml)
- [桌面端](#桌面端)
- [架构](#架构)
- [数据位置](#数据位置)
- [构建](#构建)
- [技术栈](#技术栈)
- [开源许可证](#开源许可证)

## 它解决什么

个人开发者的项目散落在各处——本地 git 仓库、Docker 镜像、cargo bin、命名行备忘录。CICBYTE 用一个**协议**把它们统一起来：

- **Registry**（YAML index）登记你的全部应用，多源合并、按优先级去重
- **manifest** 描述每个应用的安装（git / cargo / docker）与运行（command / ports / env）
- 一条命令完成**同步 → 安装 → 启动**，进程的 pid / 端口 / 日志全托管

**核心特点：**

- **纯本地** — 数据全在你的机器（SQLite + 文件目录），无云端、无账号、无订阅
- **协议驱动** — 应用用 YAML 描述，Registry 可用任意静态托管（GitHub raw / 对象存储 / 自建静态站）
- **多端一致** — 桌面端（GUI）/ CLI / MCP 共用同一个 core，行为完全一致
- **AI 原生** — 内嵌 MCP 服务器，Claude / Cursor 可直接查询应用、触发安装与启停

## 功能特性

- **Registry 同步** — 多源按 priority 合并去重、增量更新（仅 version 变更才拉 manifest）、离线读本地缓存
- **应用安装** — git clone / cargo install / docker pull，幂等、重复安装覆盖旧记录
- **进程管理** — `start`/`stop` 托管 `runtime.command`，记录 pid/port，日志 tee 到 `logs/{id}.log`，启动前端口冲突预检
- **项目扫描** — `cic scan` 启发式推断 `package.json` / `Cargo.toml` / git remote / Dockerfile，生成 manifest 草稿
- **MCP 工具** — 9 个工具让 AI 检索应用、触发安装与启停（stdio / HTTP 双传输）
- **一键安装协议** — `cicbyte://install/<id>` 唤起桌面端直达应用详情页
- **备份 / 恢复** — `data/` 导出为 zip 或目录快照

## 快速开始

### CLI（开发者 / 自动化）

```bash
cargo build --release -p cic        # 产出 target/release/cic
# 或：cargo install --path apps/cli

# 1. 添加一个 Registry 源（指向静态托管的 index.yaml）
cic registry add myreg https://example.com/index.yaml --priority 100

# 2. 同步：拉取 index + 增量缓存 manifest 到本地
cic sync

# 3. 浏览 / 安装 / 运行
cic apps                            # 列出全部应用（多源合并）
cic info webdemo                    # 查看某应用的 manifest
cic install webdemo                 # 安装（git / cargo / docker）
cic start webdemo                   # 启动（记 pid / port）
cic status webdemo                  # 查看运行状态 + 日志路径
cic stop webdemo                    # 停止
```

### 桌面端（普通用户）

从 [GitHub Releases](https://github.com/cicbyte/byte-app/releases) 获取 Windows 安装包（`.msi` / `.exe`）；当前发布周期内若暂无预编译包，按下方[构建](#构建)章节自行打包。

> 桌面端打包目标为 Windows（msi / nsis）。macOS / Linux 用户请用 CLI 或从源码构建。

## 一键安装协议（cicbyte://install）

桌面端注册了 `cicbyte://` 自定义协议。在网页、文档或 README 中放置链接，点击即可唤起 CICBYTE 桌面端并跳转到对应应用详情页（用户在详情页确认安装）：

```
cicbyte://install/webdemo
```

> 需先安装桌面端（`cicbyte://` 协议随应用注册到操作系统）。CLI / 源码用户用 `cic install <app-id>`。

## CLI 用法

`cic` 是命令行工具，所有命令支持 `--json` 输出（脚本 / AI 友好）。

| 命令 | 说明 |
|:--|:--|
| `cic registry add/list/remove/enable/disable` | Registry 源管理 |
| `cic sync` | 同步全部启用的 Registry |
| `cic apps [--json]` | 列出应用商店全部应用（多源合并） |
| `cic info <id>` | 查看某应用的 manifest |
| `cic scan <dir> [--output <path>]` | 扫描项目目录生成 manifest 草稿 |
| `cic install <id> [--method git/cargo/docker]` | 安装应用 |
| `cic update <id>` / `cic uninstall <id>` | 更新 / 卸载 |
| `cic installed` | 列出已安装应用 |
| `cic start <id>` / `cic stop <id>` / `cic status <id>` | 进程管理 |
| `cic backup --output <path>` / `cic restore <path>` | 数据备份 / 恢复 |
| `cic mcp serve [--transport stdio/http]` | 启动 MCP 服务器 |

## AI 集成（MCP）

内嵌 MCP 服务器（`rmcp` v2.2），配置到 Claude Desktop / Cursor 即可让 AI 检索与安装你的应用。**9 个工具**：

| 工具 | 说明 |
|:--|:--|
| `list_apps` | 列出应用（可按 `category` / `cached_only` 过滤） |
| `get_app` | 查看应用 manifest |
| `sync` | 同步全部 Registry |
| `list_installed` / `get_installed` | 已安装应用查询 |
| `install` / `uninstall` | 安装 / 卸载 |
| `start` / `stop` | 启动 / 停止应用 |

```jsonc
// Claude Desktop / Cursor 的 MCP 配置
{
  "mcpServers": {
    "cicbyte": { "command": "cic", "args": ["mcp", "serve"] }
  }
}
```

HTTP 模式（多客户端 / 调试）：`cic mcp serve --transport http --port 8217`

## Registry 协议（YAML）

Registry 是一个静态托管的 `index.yaml` + 每个 app 一个 manifest 文件。两者均为 YAML，可放任意静态托管（GitHub raw、对象存储、自建静态站）。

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
runtime:
  command: npm run dev
  ports: ["3000"]
```

manifest 支持 `install`（git / cargo / docker 多方式）、`runtime`（command / ports / env）、`deploy`、`docs`、`metadata`、`changelog` 等字段。用 `cic scan <dir>` 可为本地项目自动生成 manifest 草稿。

## 桌面端

Tauri v2 + Vue 3 + Ant Design Vue 构建的桌面应用，提供：

- **仪表盘** — 统计概览 + 快捷入口 + 最近应用
- **应用商店** — 卡片网格 + 分类筛选 + 搜索 + 应用详情（一键复制部署命令）
- **注册中心** — 多 Registry 源管理（添加 / 启用 / 优先级 / 同步）
- **已安装** — 列表 + 启停按钮 + 运行状态徽标
- **文档** — 内嵌 VitePress 文档站

## 架构

```
byte-app/                     Cargo workspace
├── crates/core/              cicbyte-core：业务逻辑 + 数据层 + MCP（CLI/Desktop 共享）
├── apps/cli/                 cic：CLI 命令
├── apps/desktop/             Tauri v2 + Vue 3 桌面端
│   ├── src/                  Vue 前端
│   └── src-tauri/            Rust 后端（命令层 + 应用状态）
└── skills/cicbyte/           CICBYTE 技能文档
```

核心逻辑收敛到一个 Rust crate（`cicbyte-core`），CLI 与桌面端共享同一套业务逻辑与数据层，保证行为一致。

## 数据位置

```
~/.cicbyte/byte-app/                ← app 根目录（CICBYTE_HOME 可覆盖）
├── config/config.toml              ← data_dir / API Key
└── data/                           ← 数据目录
    ├── db/cicbyte.db             ← SQLite（registries + installed_apps）
    ├── store/                      ← Registry 缓存（index + manifest）
    ├── installed/{category}/{id}/  ← git 安装的应用
    └── logs/{id}.log               ← 应用运行日志
```

`config/` 固定在 app 根；`data/` 可移动到外置硬盘 / 网盘同步目录。

## 构建

```bash
# 前置：Rust (stable)、Node.js 18+、pnpm

# CLI + core + desktop 后端
cargo build --workspace
cargo test -p cicbyte-core

# 桌面端开发模式（启动窗口）
cd apps/desktop && pnpm install && pnpm tauri dev

# 桌面端打包（产出 msi / nsis）
cd apps/desktop && pnpm tauri build
```

## 技术栈

| 层 | 选型 |
|:--|:--|
| 语言 | Rust |
| 数据库 | SQLite（rusqlite bundled，零外部依赖） |
| HTTP | reqwest + rustls（纯 Rust TLS） |
| MCP | 官方 `rmcp`（stdio + StreamableHTTP） |
| 桌面 | Tauri v2 |
| 前端 | Vue 3 + Ant Design Vue + Pinia |
| 文档 | VitePress |

## 开源许可证

[MIT](LICENSE) © cicbyte
