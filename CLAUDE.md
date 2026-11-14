# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

byte-pass —— 本地优先、零知识、端到端加密的密码管理器。Argon2id 密钥派生（64 MiB 内存）+ XChaCha20-Poly1305 加密，主密码仅存在于内存（Zeroizing 自动清零）。多端共用同一份 core 逻辑：桌面端（GPUI + gpui-kit 原生）/ 命令行 CLI（`bp`，clap）/ 终端 TUI（ratatui）/ 移动端（Flutter）。

**品牌规则**：`cicbyte` 是组织/命名空间（GitHub org、identifier 前缀），`byte-pass` 是应用名。productName、窗口标题、包名、配置文件前缀（`byte-pass-*`）、导出文件名一律用 byte-pass；identifier 为 `com.cicbyte.byte-pass`。数据目录 `~/.cicbyte/apps/byte-pass` 是历史布局，不要改（会丢用户数据）。

## 常用命令

### Rust（core + CLI + 桌面端）

前置：Rust stable（见 README 徽标 1.100+）。

```bash
cargo build -p byte-pass-gpui          # 构建原生桌面端
cargo build --workspace                # 全量构建（core + bp + desktop-gpui）
cargo test -p byte-pass-core           # core 单测（强度/策略/回收站/导出/TOTP）
cargo test -p byte-pass-gpui           # 纯逻辑单测（tests/logic.rs；bin 因 gpui 宏展开 test=false）
cargo test -p byte-pass-core crypto    # 按模块名过滤
cargo build -p byte-pass-cli --release # 产出 bp（release 体积优先）
```

### 桌面端（apps/desktop-gpui）

GPUI + gpui-kit 原生窗口、手绘控件、Win32 集成（托盘 / 全局快捷键 / 锁屏联动 / Windows Hello）。入口 `src/main.rs`，壳层 `src/shell.rs`，页面在 `src/screens/`，自绘控件在 `src/widgets/`。

- `src/screens/settings_appearance.rs`：设置-外观分区（6 套配色预设 / 壁纸 / 动画）
- `src/theme_colors.rs`：配色预设派生规则；`src/style.rs`：`Palette` 运行时调色板

### 文档站（apps/docs）

VitePress 文档源（`index / guide / cli / sync`）；构建产物 `.vitepress/dist`，`apps/desktop-gpui/build.rs` 构建时拷到 exe 旁 `docs/`，应用内通过本地静态服务 + 内嵌 WebView2 阅读。

```bash
cd apps/docs
pnpm install
pnpm build                              # 生成 .vitepress/dist
cd ../..
cargo build -p byte-pass-gpui           # 重新构建才会把 docs 拷到 exe 旁
```

### 集成测试（tests/，pytest + uv）

```bash
cd tests
uv sync               # 安装依赖
uv run pytest         # 全量（约 13 分钟，见下）
uv run pytest -m vault
```

- 测试通过调用 `target/debug/bp.exe` 走完整数据流，**先 `cargo build -p byte-pass-cli`（或 `--workspace`）再跑 pytest**。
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
├── config/
│   ├── config.json              ← 应用配置（auto_lock_minutes 等，多端共用）
│   ├── byte-pass-ui.json        ← 原生界面偏好（明暗 / 预设 / 壁纸 / 动画）
│   └── biometric/<库>.bin       ← Windows Hello 快速解锁的 DPAPI 封存密钥
└── wallpapers/                  ← 壁纸文件
```

### 关键机制

- **软删除**：`delete_entry` 置 `deleted=true`；**任何新查询必须过滤 `deleted`**（search/favorites/archived 已处理）。`purge_entry` 才是真删。
- **TOTP**：secret 支持 `otpauth://totp/` URI（SHA256/8位/自定义周期）与纯 Base32（默认 SHA1/6位/30s），由 core `commands::generate_totp` 统一实现（原生桌面端 `screens/totp.rs` 封装）。
- **密码强度双轨**：`meets_password_policy()` 是创建/改密硬门槛（≥8 位 + 四字符集）；`check_password_strength()` 仅界面展示。
- **加密导出导入**：`export_entries` 的 EncryptedJson 用独立随机盐；`import_entries/parse_import_entries` 接受 `password: Option<&str>`，识别信封需密码解密。
- **Windows Hello 快速解锁**：`apps/desktop-gpui/src/biometric.rs`（DPAPI 封存 + UserConsentVerifier 弹窗，UI 线程 begin + 轮询，勿同步 `.get()`）+ 解锁页 / 设置页调用。core 的 `delete_vault` 会清理封存文件。
- **系统锁屏联动**：`apps/desktop-gpui/src/system_events.rs`（Windows message-only 窗口监听 WTS 锁定 + 电源挂起）→ `AppState::lock()` + `notify_locked()`；`AppState::lock_epoch` 递增，快速窗口轮询到变化即隐藏并清空输入。
- **自动锁定**：外壳 `check_auto_lock` 500ms 轮询 `VaultState.last_activity`（按「距上次操作本应用」计时，用户在操作其他程序时也照常倒计时；`activity::mouse_probe` + `observe_keystrokes` 维护，快速窗口唤出/按键也刷新）；CLI shell = 命令执行前检查；TUI = 按键时检查超时即退出。**任何新解锁路径必须 `record_activity()`，新增窗口/输入入口也要刷新活动时间**。
- **剪贴板自动清除**：`apps/desktop-gpui/src/clipboard.rs` 到点读取剪贴板比对，仅当仍是本次复制文本才清空；时长读 `clipboard_clear_seconds`。
- **文档站**：`apps/desktop-gpui/src/docs_server.rs`（tiny_http `127.0.0.1:8767`）+ `webview.rs`（wry/WebView2 独立线程自带消息泵，禁止在 UI 线程创建/操作）。**可选功能、默认关闭**（`prefs.docs_enabled`）：未开启时侧栏无「文档」入口、不起服务、不建 webview；用户在「设置 → 偏好 → 内置文档」开启后才显示并预热，关闭时 `webview::shutdown()` + `docs_server::stop()`（服务线程 ≤200ms 释放端口，可重新开启）。文档产物仍随包附带（约 1 MB），保证开启后离线可用。

### 桌面端结构（apps/desktop-gpui/src）

- `main.rs`：启动、窗口选项（1280×800 / 最小 900×600 / 自绘标题栏）、单实例、文档服务预热（仅开启了内置文档时）
- `shell.rs`：侧栏 / 顶栏 / 面包屑 / 内容面板 / 文档 webview 定位 / 自动锁定巡检 / 屏幕懒建缓存
- `quick.rs`：托盘、全局快捷键、QuickSearch / QuickAdd 独立窗口（PopUp、always on top）
- `screens/`：unlock、list、entry_form（新建/详情抽屉）、flag_list、audit、trash、meta_manager、generator（工具）、totp、docs、settings、settings_appearance、settings_common
- `widgets/`：Button、TextInput、TextareaInput、空状态、shell_panel、form 控件、select_single、slider、tag_input、menu
- `theme.rs` / `theme_colors.rs` / `style.rs` / `prefs.rs` / `wallpaper.rs`：主题、调色板、偏好、壁纸

### 改动位置对应

- 业务逻辑：只改 `crates/core`（CLI / 桌面端 / 移动端共用）
- 桌面端新增功能：`apps/desktop-gpui/src/screens/` + `shell.rs`（如需路由在 `route.rs` 加 `Route` 分支）
- 设置页各分区：`settings.rs` 的 `Tab` 枚举 + `render_*`；外观分区在 `settings_appearance.rs`
- 文档：改 `apps/docs/*.md` 后 `pnpm build` 并重新 `cargo build -p byte-pass-gpui`

## 关键约定与陷阱

- **CLI 日志写 stderr**。任何打到 stdout 的内容都会破坏 CLI 输出与 TUI 渲染。
- **GPUI 渲染约束**：不要在 `render` 中做阻塞操作或重计算；复用已缓存的 `Entity<InputState>` 等实体。
- **Windows Hello**：`IAsyncOperation` 禁止在 UI 线程 `.get()`（会死锁）；`HelloPrompt::begin` 在 UI 线程发起，结果由 `poll()` 轮询；弹窗无属主会被主窗口遮挡，用 `win32::raise_new_credential_dialog` 按已知 PID 差集只前置新弹窗。
- **WebView2 文档内嵌**：必须在独立线程（带消息泵）创建和维护，主线程只发 channel 命令，否则重入 gpui 的 `RefCell` 导致 panic。
- **release 体积优先**：`[profile.release]` 为 `opt-level="z"` + lto + strip + `panic="abort"`。
- **窗口操作**：quick-search / quick-add 是独立 PopUp 窗口（`WS_EX_TOOLWINDOW | WS_EX_TOPMOST`），隐藏于托盘时不要依赖前端定时器（后端 `lock_epoch` 轮询清空）。
- **安全基线**（改动加密相关必读）：每次保存生成新 nonce；save_vault 原子写 + fd_lock；HIBP 仅传 SHA-1 前 5 位；UI 不放敏感明文；外链仅允许 http/https（`win32::is_web_url`）。
