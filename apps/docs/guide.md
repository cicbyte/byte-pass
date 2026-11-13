# 快速开始

byte-pass 提供桌面端、命令行 CLI、终端 TUI 与移动端 App 四种使用方式，共享同一份核心逻辑。

## 桌面端

```bash
git clone https://github.com/cicbyte/byte-pass.git
cd byte-pass && cargo run -p byte-pass-gpui
```

首次启动进入解锁页（新建 / 选择保险库）：

1. **新建保险库**——设置名称与主密码（至少 8 位，含大小写字母、数字和符号）
2. **解锁**——输入主密码；启用 Windows Hello 后可用指纹 / 人脸 / PIN 快速解锁
3. **管理条目**——添加、搜索、收藏、归档；删除的条目进入回收站可恢复

## CLI

```bash
cargo build -p byte-pass-cli --release
# 可执行文件位于 target/release/bp
```

```bash
bp init --name personal          # 创建保险库
bp add --vault personal          # 添加条目（交互式）
bp list --vault personal         # 列出条目
bp vault default personal        # 设为默认，之后无需 --vault
```

## Shell（交互模式）

输入一次密码后免密操作，闲置超时自动锁定：

```bash
bp shell

personal> list
personal> get GitHub
personal> copy GitHub pass
personal> trash                  # 移入回收站
personal> exit
```

## TUI（终端界面）

```bash
bp tui --vault personal
```

快捷键：`←→` 切换面板 · `j/k` 导航 · `c` 复制密码 · `f` 收藏 · `/` 搜索 · `q` 退出

## 数据目录

默认 `~/.cicbyte/apps/byte-pass/`：

| 路径 | 内容 |
| --- | --- |
| `vaults/*.bps` | 加密保险库文件 |
| `vaults/vaults.json` | 保险库注册表（名称与提示） |
| `config/config.json` | 应用配置（自动锁定等） |
| `config/biometric/*.bin` | Windows Hello 快速解锁密钥（仅当前 Windows 账户可解密） |

## 下一步

- [CLI 命令参考](/cli) — `bp` 全部命令
- [局域网同步](/sync) — 桌面端与移动端数据同步
