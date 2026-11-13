# CLI 命令

`bp` 是 byte-pass 的命令行入口。除 `init` 外的命令均需指定保险库：`--vault <名称>`，或先用 `bp vault default <名称>` 设为默认。

## 保险库管理

| 命令 | 说明 |
| --- | --- |
| `bp init [--name <n>] [--hint <h>]` | 创建保险库 |
| `bp vault default <name>` | 设为默认保险库 |
| `bp vault list` | 列出全部保险库 |

## 条目管理

| 命令 | 说明 |
| --- | --- |
| `bp add` | 添加条目（交互式） |
| `bp list [--category <c>] [--search <kw>]` | 列出条目 |
| `bp get <标题> [--clip]` | 查看条目（`--clip` 复制密码到剪贴板） |
| `bp edit <标题>` | 编辑条目（交互式） |
| `bp rm <标题>` | 移入回收站（可恢复） |
| `bp trash` | 查看回收站 |
| `bp restore <标题>` | 从回收站恢复 |

## 工具

| 命令 | 说明 |
| --- | --- |
| `bp gen [--length <n>] [--no-symbols] [--passphrase]` | 生成随机密码 / 口令短语 |
| `bp totp <标题>` | 获取条目的 TOTP 验证码 |
| `bp check <标题>` | HIBP 泄露检查 |

## 交互模式

| 命令 | 说明 |
| --- | --- |
| `bp shell` | 交互式 Shell，一次解锁免密操作，闲置自动锁定 |
| `bp tui` | 终端图形界面 |

Shell 内置命令：`list` `get` `copy` `add` `rm` `edit` `fav` `archive` `search` `categories` `tags` `gen` `totp` `trash` `help` `exit`
