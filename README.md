<div align="center">

# byte-pass

**本地优先 · 零知识 · 端到端加密密码管理器**

[English](README.en.md) | 中文

![License](https://img.shields.io/badge/license-MIT-blue)
![Rust](https://img.shields.io/badge/Rust-1.100+-orange)
![GPUI](https://img.shields.io/badge/GPUI-native-8a2be2)

</div>

---

## 为什么选择 byte-pass？

你的密码**永远不离开你的设备**。byte-pass 使用 Argon2id 密钥派生 + XChaCha20-Poly1305 端到端加密，主密码仅在本地内存中存在，关闭即销毁。

- 🔐 **零知识架构** — 没有云端，没有后门，没有数据外泄风险
- 🖥️ **多端覆盖** — 桌面 GUI（GPUI 原生）/ 命令行 CLI / 终端 TUI / 移动端 App，共享同一份核心
- 🏦 **多保险库** — 按场景隔离密码（个人、工作、家庭）
- 🔑 **TOTP 双因素** — 内置验证码生成（Base32 / otpauth:// URI），无需额外 Authenticator
- 🫆 **Windows Hello** — 指纹 / 人脸 / PIN 快速解锁，免输主密码（Windows）
- 🔗 **局域网同步** — 移动端扫码 / 配对串连接桌面端，只传密文、revision 防回滚
- ♻️ **回收站** — 条目软删除，误删可恢复
- 🔒 **自动锁定** — 闲置超时 + 系统锁屏/睡眠联动
- 🎨 **主题系统** — 深色/浅色/自定义主题 + 壁纸 + 动画

---

## 截图

### 桌面端

<div align="center">
  <img src="images/多保险库支持.png" width="45%" alt="多保险库" />
  <img src="images/详情.png" width="45%" alt="条目详情" />
</div>
<div align="center">
  <img src="images/登录.png" width="45%" alt="登录界面" />
  <img src="images/自动锁定.png" width="45%" alt="自动锁定" />
</div>
<div align="center">
  <img src="images/工具箱.png" width="45%" alt="工具箱" />
  <img src="images/回收站.png" width="45%" alt="回收站" />
</div>
<div align="center">
  <img src="images/主题系统.png" width="45%" alt="主题系统" />
</div>

### 终端

<div align="center">
  <img src="images/tui.png" width="70%" alt="TUI 终端界面" />
</div>

---

## 快速开始

### 桌面端（GPUI 原生）

```bash
git clone https://github.com/cicbyte/byte-pass.git
cd byte-pass
cargo run -p byte-pass-gpui
```

> 旧版桌面端（Tauri v2 + Vue 3）保留在 `apps/desktop`：`cd apps/desktop && pnpm install && pnpm tauri dev`。
> 文档站源码同在该目录（VitePress），`pnpm docs:build` 构建后由桌面端内嵌阅读。

### CLI

```bash
cargo build -p byte-pass-cli --release

# 创建保险库
bp init --name personal

# 添加条目
bp add --vault personal

# 列出条目
bp list --vault personal

# 设置默认保险库（之后无需 --vault）
bp vault default personal
```

### Shell（交互模式）

```bash
# 进入交互式 Shell，输入一次密码后免密操作
bp shell

personal> list
personal> get GitHub
personal> copy GitHub pass
personal> trash
personal> exit
```

### TUI（终端界面）

```bash
# 启动终端 TUI 界面
bp tui --vault personal
```

快捷键：`←→` 切换面板 · `j/k` 导航 · `c` 复制密码 · `f` 收藏 · `/` 搜索 · `q` 退出

---

## 功能特性

### 密码管理
- 条目 CRUD（标题、用户名、密码、URL、备注、分类、标签）
- 条目右侧抽屉（详情 / 编辑 / 复制 / 收藏 / 归档 / 删除，含 TOTP 活码）
- 回收站（软删除、恢复、彻底删除、一键清空）
- 收藏夹 / 归档管理
- 分类 + 标签双维度组织
- 全文搜索（标题、用户名、URL、备注、标签）
- 密码生成器（自定义长度、字符集、排除易混淆字符）
- 口令短语生成（1024 词表，可配置词数和分隔符）
- TOTP 双因素验证码生成（Base32 / otpauth:// URI，支持 SHA256/SHA512、8 位、自定义周期）

### 安全
- Argon2id 密钥派生（64 MiB 内存）
- XChaCha20-Poly1305 端到端加密
- 内存密钥自动清零（Zeroizing）
- 自动锁定（可配置空闲时间；CLI Shell / TUI 同样支持）
- 系统锁屏 / 睡眠联动自动锁定（Windows）
- Windows Hello 快速解锁（指纹 / 人脸 / PIN，主密钥经 DPAPI 封存）
- 密码强度指示器
- HIBP 泄露检查（Have I Been Pwned）

### 数据
- JSON / CSV 导出（CSV 含公式注入转义）
- 加密 JSON 导出（独立盐 + 新 nonce，可再次导入恢复）
- JSON / CSV / 加密 JSON 导入（带预览确认，加密文件自动提示密码）
- .bps 保险库文件导入
- 保险库密码修改
- 局域网同步（桌面端作服务端；HMAC 配对认证 + revision 防回滚，配对 QR / 配对串）

### 界面
- 工具箱（卡片式工具集合，弹框即用即走）
- 卡片 / 列表双视图切换
- 深色 / 浅色主题 + 6 套配色预设 + 自定义色板（主题可导入 / 导出 JSON）
- 自定义壁纸系统（模糊、遮罩、面板透明度调节）
- 动画系统
- 快速搜索 / 快速添加独立窗口（全局快捷键唤出，系统托盘常驻）
- VitePress 文档站内嵌（应用内阅读）
- 空状态插图

---

## 技术架构

```
byte-pass/
├── crates/core/           # 核心加密与业务逻辑（Rust）
│   ├── src/crypto.rs      # Argon2id + XChaCha20-Poly1305
│   ├── src/vault.rs       # 保险库文件管理
│   ├── src/model.rs       # 数据模型
│   └── src/commands/      # 业务命令（CRUD、搜索、生成、TOTP、HIBP）
├── apps/desktop-gpui/     # 桌面端（GPUI + gpui-kit，当前主力）
├── apps/desktop/          # 旧桌面端（Tauri v2 + Vue 3）+ VitePress 文档源
├── apps/app/              # 移动端（Flutter）
└── apps/cli/              # 命令行（CLI + TUI）
    └── src/               # clap CLI + ratatui TUI
```

| 层级 | 技术栈 |
|---|---|
| 加密 | Argon2id · XChaCha20-Poly1305 · SHA-1 (HIBP) |
| 桌面端 | Rust · GPUI / gpui-kit · wry（WebView2 文档内嵌） |
| 旧桌面端 | Tauri v2 · Vue 3 · Ant Design Vue |
| 移动端 | Flutter |
| CLI | clap · ratatui · crossterm |
| 测试 | cargo test · pytest · uv |

---

## 项目结构

| 目录 | 说明 |
|---|---|
| `crates/core/` | 核心库 — 加密、数据模型、业务逻辑 |
| `apps/desktop-gpui/` | 桌面端 — GPUI 原生（当前主力） |
| `apps/desktop/` | 旧桌面端 — Tauri + Vue 3（含 VitePress 文档源） |
| `apps/app/` | 移动端 — Flutter |
| `apps/cli/` | CLI — `bp` 命令行 + TUI |
| `tests/` | 测试套件 — pytest + YAML 测试数据 |
| `images/` | 截图资源 |

---

## 测试

```bash
# Rust（核心单测 + CLI + 桌面端纯逻辑）
cargo test --workspace

# CLI 集成测试
cd tests && uv sync

# 运行全部测试
uv run pytest

# 运行特定模块
uv run pytest -m entry      # 条目测试
uv run pytest -m vault      # 保险库测试
uv run pytest -m generator  # 密码生成测试
```

---

## 贡献

欢迎贡献！请遵循以下流程：

1. Fork 本仓库
2. 创建特性分支 (`git checkout -b feature/amazing-feature`)
3. 提交改动 (`git commit -m 'feat: add amazing feature'`)
4. 推送分支 (`git push origin feature/amazing-feature`)
5. 创建 Pull Request

---

## 许可证

[MIT License](LICENSE) © cicbyte
