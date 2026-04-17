# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

CICBYTE（bytelog-desktop / 仓库 `byte-app`）——协议驱动的个人开发项目应用市场。用一套 YAML 协议（Registry index + manifest）描述项目，一键**同步、安装、运行**。桌面端（Tauri+Vue）/ CLI（`cic`）/ MCP 三端共用同一份 core 逻辑与数据。

## 常用命令

### Rust（CLI + core + 桌面端后端）

```bash
cargo build --workspace              # 全量构建（core + cic + desktop 后端）
cargo build --release -p cic         # 产出 target/release/cic（release 体积优先）
cargo test -p cicbyte-core           # 跑 core 全部测试
cargo test -p cicbyte-core registry  # 跑单个测试模块/用例（传名字片段过滤）
cargo build -p cic --no-default-features  # 关掉 mcp feature 验证核心可独立编译
```

### 桌面端（apps/desktop）

需前置：Rust stable、Node.js 18+、pnpm。

```bash
cd apps/desktop
pnpm install
pnpm tauri dev        # 启动桌面窗口（dev，会拉起 Vite dev server @ :1420）
pnpm tauri build      # 打包，产出 msi / nsis（仅 Windows 目标）
pnpm dev              # 仅前端（Vite），不启动 Tauri 外壳
pnpm typecheck        # vue-tsc --noEmit，前端类型检查
pnpm docs:dev         # VitePress 文档站本地预览
pnpm docs:build       # 构建文档站（含 scripts/copy-docs.mjs 拷贝到前端可访问处）
```

测试主要在 Rust 侧（`crates/core/src/service/tests/`、`db/schema/tests.rs`）；前端目前无测试套件。

## 架构

### 单一真相源：`cicbyte-core`

这是最关键的设计。**所有业务逻辑收敛在 `crates/core` 的 `ProjectService`**，CLI（`apps/cli`）和桌面端 Rust 后端（`apps/desktop/src-tauri`）都是薄封装，仅实现各自的 transport（命令行 / Tauri command）与 UI 层。修改业务逻辑时，默认只动 core，两端的对外行为就会同步变化——这是三端一致的保证。

`ProjectService`（`crates/core/src/service/mod.rs`）持有：
- `db: Database` — SQLite（rusqlite bundled），表见 `db/`
- `storage: ProjectStorage` — 文件目录句柄
- `data_root` — app 根目录

各业务域按文件拆分为 `impl ProjectService` 扩展方法：
- `service/registry.rs` — Registry 同步（多源按 priority 合并去重、增量缓存 manifest）
- `service/install.rs` — 应用安装/更新/卸载（git / cargo / docker）
- `service/process.rs` — 进程启停（记 pid/port、日志 tee 到 `logs/{id}.log`）
- `service/scan.rs` — 本地项目启发式扫描生成 manifest 草稿
- `service/config_backup.rs` — 数据目录配置 + 备份/恢复

### MCP 是 core 的 feature

`cicbyte-core` 的 `mcp` 是一个 cargo feature（依赖 `rmcp`/`schemars`/`axum`/`tokio`）。CLI 和桌面端都启用它（`features = ["mcp"]`）。工具实现见 `crates/core/src/mcp/tools/`，返回 **Markdown 文本**（AI 友好）。双 transport：stdio（Claude Desktop / Cursor）+ http（`axum`，多客户端/调试，可由桌面端管理启停）。

### 数据布局

```
app_root（~/.cicbyte/byte-app/，CICBYTE_HOME 环境变量可覆盖）
├── config/config.toml   ← 固定锚点，data_dir / preferences 落点于此
└── data/                ← 可由用户在设置页移动到任意路径（config.toml.data_dir）
    ├── db/cicbyte.db          ← registries + installed_apps 表
    ├── store/                 ← Registry 缓存（index + manifest）
    ├── installed/{cat}/{id}/  ← git 安装的应用源码
    └── logs/{id}.log          ← 托管进程日志
```

`config/` 永远在 app_root（固定锚点），`data/` 可移动。`resolve_app_root()` / `resolve_data_dir()`（`service/mod.rs`）是获取这两条路径的唯一入口。

### 桌面端三端接线

- **Rust command 层**（`apps/desktop/src-tauri/src/commands/`）：每个 `#[tauri::command]` 调 `ProjectService`；在 `lib.rs` 的 `invoke_handler!` 注册。
- **应用状态**（`state.rs`）：`AppState` 持 `Mutex<ProjectService>`（核心单例）+ MCP HTTP 服务的 `CancellationToken`。
- **前端 API**（`apps/desktop/src/api/`）：每个 Rust command 对应一个类型安全的 `invoke` 包装，按域拆到 `store.ts`/`backup.ts`/`preferences.ts`/`dialog.ts`/`wallpaper.ts`，在 `index.ts` 展平成单一 `api` 对象（`api.installApp` …）。新增 command 时三处都要同步：Rust command → `invoke_handler!` 注册 → `api/*.ts` 包装。
- **路由**（`src/router/index.ts`，hash 模式）：dashboard / store / store/:id / registries / installed / docs / settings。
- **deep-link**：桌面端注册 `cicbyte://install/<id>` 协议（`tauri-plugin-deep-link`），直达应用详情页。

## 关键约定与陷阱

- **日志必须写 stderr**。`init_tracing()`（`apps/cli/src/main.rs`）显式 `with_writer(stderr)`。MCP stdio 模式把 stdout 当作协议信道，任何打到 stdout 的内容都会破坏 JSON-RPC 流。新增打印时遵守此约定。
- **同步类阻塞调用要用 `spawn_blocking` 隔离**。`sync` 涉及 `reqwest::blocking::Client`，其内部 tokio runtime **不能在 async 上下文里 drop（会 panic）**。CLI 和桌面端的 sync 命令都用 `async + spawn_blocking` 包裹，新增网络/重 IO 的 command 时照此办理。
- **`ProjectService` 用 `std::sync::Mutex` 保护**（非 async 锁）。Tauri command 里通过 `state.svc()` 拿 guard，调用期间持有锁；不要在持锁时 `.await`。
- **release 体积优先**。`[profile.release]` 设 `opt-level="z"` + `lto` + `codegen-units=1` + `strip` + `panic="abort"`，PRD 目标 <30MB。引入新依赖前留意包体影响。
- **reqwest 用 rustls + blocking**（workspace 依赖），不依赖系统 OpenSSL，CLI 与桌面端同步调用语义一致。
- 新增业务功能时，先在 core 写逻辑 + 单测，再让 CLI command 和桌面端 command 分别调用——不要在 transport 层堆业务。
