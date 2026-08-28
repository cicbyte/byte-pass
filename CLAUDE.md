# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

byte-pass —— 本地优先、零知识、端到端加密的密码管理器。Argon2id 密钥派生（64 MiB 内存）+ XChaCha20-Poly1305 加密，主密码仅存在于内存（Zeroizing 自动清零）。三端共用同一份 core 逻辑：桌面端（Tauri v2 + Vue 3）/ CLI（`bp`，clap）/ TUI（ratatui）。

**品牌规则**：`cicbyte` 是组织/命名空间（GitHub org、identifier 前缀），`byte-pass` 是应用名。productName、窗口标题、包名、localStorage 键（`byte-pass-*`）、导出文件名一律用 byte-pass；identifier 为 `com.cicbyte.byte-pass`。数据目录 `~/.cicbyte/apps/byte-pass` 是历史布局，不要改（会丢用户数据）。

## 常用命令

### Rust（core + CLI + 桌面端后端）

```bash
cargo build --workspace              # 全量构建（core + bp + desktop 后端）
cargo test --workspace               # 全部 Rust 测试（core 单测含强度/策略/回收站/导出/TOTP）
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

**devtools**：非默认 cargo feature。开发需要控制台时 `cargo build -p byte-pass-desktop --features devtools`；发布版不可打开（安全要求）。

### 集成测试（tests/，pytest + uv）

```bash
cd tests
uv sync               # 安装依赖
uv run pytest         # 全量（约 13 分钟，见下）
uv run pytest -m vault
```

- 测试通过调用 `target/debug/bp.exe` 走完整数据流，**先 `cargo build --workspace` 再跑 pytest**。
- 每个 `bp` 调用都做一次 Argon2id 派生（64 MiB × 3 轮，单次 1-3 秒），跑满约 13 分钟属正常。
- 非交互输入通过 `BP_INPUT` 环境变量传行序列（见 `conftest.py` 的 `bp_run()`）。
- 删除测试已按**软删除语义**断言（"已移入回收站" + list 不含 + trash 含）。

## 架构

### 单一真相源：`byte-pass-core`（crates/core）

所有业务逻辑收敛在 core，CLI 和桌面端只是薄封装。修改业务逻辑默认只动 core。

```
crates/core/src/
├── crypto.rs        # Argon2id + XChaCha20-Poly1305 + 强度评分/密码硬性策略
├── vault.rs         # .bps 保险库、vaults.json 注册表、原子写、unlock_vault_with_key
├── model.rs         # Entry（含 deleted/deleted_at 软删除字段）/ KdfParams / Config
├── error.rs
└── commands/        # entry（含回收站 trash/restore/purge/empty）
                     # collection（收藏/归档，均排除已删）
                     # export（JSON/CSV/加密JSON 导出+导入，CSV 公式注入转义）
                     # generator / totp（otpauth URI 兼容）/ hibp / clipboard / validate
```

### 数据布局

```
~/.cicbyte/apps/byte-pass/
├── vaults/
│   ├── vaults.json              ← 保险库注册表（名称 → .bps 文件 + 提示）
│   └── *.bps                    ← 加密保险库文件（软删除条目仍在其中）
└── config/
    ├── config.json              ← 应用配置（auto_lock_minutes 等，三端共用）
    └── biometric/<库>.bin       ← Windows Hello 快速解锁的 DPAPI 封存密钥
```

### 关键机制

- **软删除**：`delete_entry` 置 `deleted=true`；**任何新查询必须过滤 `deleted`**（search/favorites/archived 已处理）。`purge_entry` 才是真删。
- **TOTP 双端一致**：secret 支持 `otpauth://totp/` URI（SHA256/8位/自定义周期）与纯 Base32（默认 SHA1/6位/30s）。Rust 端（totp-rs otpauth feature）与前端（`src/utils/totp.ts`，otpauth 库）必须同步维护。
- **密码强度双轨**：`meets_password_policy()` 是创建/改密硬门槛（≥8 位 + 四字符集）；`check_password_strength()` 仅界面展示。
- **加密导出导入**：`export_entries` 的 EncryptedJson 用独立随机盐；`import_entries/parse_import_entries` 接受 `password: Option<&str>`，识别信封需密码解密。
- **Windows Hello 快速解锁**：`src-tauri/src/biometric.rs`（DPAPI 封存 + UserConsentVerifier 弹窗）+ `commands/biometric.rs`（status/enable/disable/unlock 四命令）。core 的 `delete_vault` 会清理封存文件。
- **系统锁屏联动**：`src-tauri/src/system_events.rs`（Windows message-only 窗口监听 WTS 锁定 + 电源挂起）→ 锁定 + `broadcast_lock`。
- **锁定联动**：`broadcast_lock(app)` 隐藏 quick 窗口并向主窗口广播 `vault:locked`；quick 页面自身还监听事件 + 5 秒轮询兜底。**任何新增锁定路径都应调用它**。
- **自动锁定**：桌面 = 前端闲置计时 + `lock_vault!` 宏兜底；CLI shell = 命令执行前检查；TUI = 按键时检查超时即退出。**任何新解锁路径必须 `record_activity()`**（否则白屏 bug 复发）。

### 桌面端接线（新增命令三处同步）

1. **Rust command**：`apps/desktop/src-tauri/src/commands/`（按域拆文件）
2. **注册**：`src-tauri/src/lib.rs` 的 `invoke_handler!`
3. **前端包装**：`apps/desktop/src/api/`（vault.ts / system.ts 等），按现有模式返回 `{success, data, error}`

### 前端页面（src/views/）

list / favorites / **trash**（回收站）/ archive / categories / tags / **tools**（工具箱单页，工具以 Modal 弹框打开，弹框组件在同目录 components/）/ settings / unlock / quick-add / quick-search。旧独立页 /generator、/totp 已删除。

## 关键约定与陷阱

- **多词参数必须 snake_case**：前端 invoke 统一 snake_case 传参，Tauri v2 默认按 camelCase 匹配。**新增命令的参数名含多个单词时必须加 `#[tauri::command(rename_all = "snake_case")]`**，否则运行期 "missing required key"（编译期不报错）。现有范例：`generate_passphrase`、`change_vault_password`。
- **CLI 日志写 stderr**。任何打到 stdout 的内容都会破坏 CLI 输出与 TUI 渲染。
- **浮层（Modal/Dropdown/Tooltip/Popover）必须用不透明 orig 变量**：壁纸系统会把 `--bg-*` 混入透明度（`--wp-panel-alpha`），浮层浮在页面内容之上会透底，用 `--bg-card-orig` / `--bg-elevated-orig`（见 global.css 注释）。
- **release 体积优先**：`[profile.release]` 为 `opt-level="z"` + lto + strip + `panic="abort"`。
- **窗口操作**：quick-search / quick-add 是独立 HTML 入口（vite rollupOptions.input），`alwaysOnTop`，隐藏于托盘时前端定时器可能被节流（锁定兜底靠后端宏 + 轮询）。
- **安全基线**（改动加密相关必读）：每次保存生成新 nonce；save_vault 原子写 + fd_lock；HIBP 仅传 SHA-1 前 5 位；localStorage 无敏感数据；capabilities 无 fs/shell 权限。完整审计见 `dev-docs/2026-08-29-安全审计与功能完备度.md`。
