# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

byte-pass —— 本地优先、零知识、端到端加密的密码管理器。Argon2id 密钥派生（64 MiB 内存）+ XChaCha20-Poly1305 加密，主密码仅存在于内存（Zeroizing 自动清零）。三端共用同一份 core 逻辑：桌面端（Tauri v2 + Vue 3）/ CLI（`bp`，clap）/ TUI（ratatui）。

## 常用命令

### Rust（core + CLI + 桌面端后端）

```bash
cargo build --workspace              # 全量构建（core + bp + desktop 后端）
cargo test --workspace               # 全部 Rust 测试
cargo test -p byte-pass-core         # 只跑 core 测试
cargo test -p byte-pass-core crypto  # 按模块名过滤
cargo build -p byte-pass-cli --release  # 产出 bp（release 体积优先）
```

### 桌面端（apps/desktop）

前置：Rust stable、Node.js 18+、pnpm。

```bash
cd apps/desktop
pnpm install
pnpm tauri dev        # 启动桌面窗口（拉起 Vite dev server @ :1420，strictPort）
pnpm tauri build      # 打包（Windows 产出 msi/nsis）
pnpm build            # vue-tsc 类型检查 + vite build → dist/
pnpm typecheck        # 仅 vue-tsc --noEmit
```

**陷阱**：`src-tauri` 的 Tauri 配置 `frontendDist: "../dist"`，`cargo build --workspace` 前必须先跑过一次 `pnpm build`，否则 `tauri::generate_context!` 宏在编译期报 "frontendDist 不存在"。

**陷阱**：项目是 ESM（`"type": "module"`），`vite.config.ts` 里不能用 `__dirname`，要用 `fileURLToPath(new URL("./...", import.meta.url))`。

### 集成测试（tests/，pytest + uv）

```bash
cd tests
uv sync               # 安装依赖
uv run pytest         # 全量（约 13 分钟，见下方说明）
uv run pytest -m vault        # 按标记
uv run pytest test_vault.py   # 按文件
```

- 测试通过调用 `target/debug/bp.exe` 二进制走完整数据流，**先 `cargo build --workspace` 再跑 pytest**，二进制不存在会 skip。
- 每个 `bp` 调用都要做一次 Argon2id 派生（64 MiB × 3 轮，单次 1-3 秒），37 个用例跑满约 13 分钟属正常，不是卡死。
- 非交互输入通过 `BP_INPUT` 环境变量传行序列（见 `conftest.py` 的 `bp_run()`）。

## 架构

### 单一真相源：`byte-pass-core`（crates/core）

所有业务逻辑收敛在 core，CLI 和桌面端只是薄封装（transport + UI）。修改业务逻辑默认只动 core，两端对外行为自动同步。

```
crates/core/src/
├── crypto.rs        # Argon2id + XChaCha20-Poly1305 + 密码强度/策略
├── vault.rs         # .bps 保险库文件、vaults.json 注册表、文件 advisory 锁
├── model.rs         # Entry / VaultHeader / KdfParams / PasswordOptions 等
├── error.rs         # thiserror 错误定义
└── commands/        # 业务域：entry / category / tag / collection /
                     # export（JSON/CSV） / generator / totp / hibp / clipboard / validate
```

### 数据布局

```
~/.cicbyte/apps/byte-pass/       ← data_dir()（vault.rs，唯一入口）
├── vaults/
│   ├── vaults.json              ← 保险库注册表（名称 → .bps 文件映射 + 提示）
│   └── *.bps                    ← 加密保险库文件
└── config/config.json           ← 应用配置
```

### 桌面端三端接线

新增一个桌面端功能要同步三处，缺一不可：

1. **Rust command**：`apps/desktop/src-tauri/src/commands/`（按域拆文件：entry / vault / category / tag / collection / data / config / system / tool / wallpaper）
2. **注册**：`src-tauri/src/lib.rs` 的 `invoke_handler!`
3. **前端包装**：`apps/desktop/src/api/`（vault.ts / preferences.ts / wallpaper.ts / dialog.ts），`index.ts` 展平为单一 `api` 对象

前端页面在 `src/views/`（list / favorites / archive / categories / tags / generator / totp / unlock / settings / quick-add / quick-search），状态在 `src/stores/`（Pinia）。quick-add 和 quick-search 是独立 HTML 入口（见 `vite.config.ts` rollupOptions.input）。

### CLI 结构

`apps/cli/src/`：`main.rs`（clap 子命令：init / add / list / get / edit / rm / gen / totp / export / shell / tui）、`shell.rs`（交互式 Shell，输入一次密码后免密操作）、`tui.rs`（ratatui 双面板界面）。

## 关键约定与陷阱

- **密码强度双轨制**。`crypto::meets_password_policy()` 是硬性策略（≥8 位 + 大小写 + 数字 + 符号），用于创建/修改保险库的门槛；`crypto::check_password_strength()` 是启发式评分（0-7 分 → 弱/中/强/非常强），**仅供 UI 展示，不做门槛**。两件事不要混用：评分含扣分逻辑（常见弱词 -3、序列 -1 等），正常密码也可能低分，拿它当门槛会误拒。
- **评分不要下溢**。评分函数匹配分支的 `_ =>` 兜底是"非常强"，扣分前必须 `score.max(0)` 钳制，否则负分会被评为最高等级（历史 bug，有单测守护）。
- **CLI 日志写 stderr**。任何打到 stdout 的内容都会破坏 CLI 的机器可读输出和 TUI 渲染。
- **release 体积优先**。`[profile.release]` 为 `opt-level="z"` + lto + strip + `panic="abort"`。引入新依赖前评估包体影响。
- **测试密码**。集成测试统一用 `tests/data/test_data.yaml` 里的数据（如保险库密码 `Test@12345678`），改密码策略时注意它会先过 `meets_password_policy`。
