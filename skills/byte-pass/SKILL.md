---
name: byte-pass
description: byte-pass 密码管理器 CLI（`bp`）使用指南——创建/解锁保险库、查条目密码、增删改条目、生成密码、TOTP、回收站、HIBP 泄露检查、多保险库管理，以及脚本化非交互调用（BP_INPUT / 管道喂输入）。当用户要「用命令行管密码」「查/加/删某个账号密码」「生成随机密码」「取 TOTP 验证码」「看看密码泄露没」「管理保险库/vault」「bp 命令怎么用」时使用——提到 "bp 命令"、"bp init/list/get/add"、"保险库"、"密码管理器"、"命令行取密码" 时触发。
---

# byte-pass CLI（`bp`）

`bp` 是 byte-pass 密码管理器的命令行工具：本地优先、零知识、端到端加密（Argon2id + XChaCha20-Poly1305）。数据在 `~/.cicbyte/apps/byte-pass`，与桌面端共用。

## 找到 bp

```bash
bp --help                      # 已在 PATH
cargo build -p byte-pass-cli   # 源码构建：target/debug/bp
```

## 命令一览

```bash
bp init [-n 名称] [--hint 提示]        # 创建保险库（交互输两次主密码，≥8 位）
bp list [-c 分类] [-s 关键词]          # 列出条目（表格：ID/标题/用户名/分类）
bp get <ID或标题> [-c]                 # 查看条目；-c 复制密码到剪贴板
bp add                                 # 交互式新增（密码留空则自动生成）
bp edit <ID或标题>                     # 交互式编辑（留空保持原值）
bp rm <ID或标题>                       # 删除 → 移入回收站（y/n 确认）
bp trash                               # 查看回收站
bp restore <ID或标题>                  # 从回收站恢复
bp gen [-l 长度] [-p] [-w 词数] [--separator 分隔符] [--no-symbols] [--no-ambig]
                                       # 生成随机密码；-p 口令模式
bp totp <ID或标题>                     # 取 TOTP 验证码（显示码 + 剩余秒）
bp check [ID或标题]                    # HIBP 泄露检查；不带参数则手输密码
bp tui                                 # 终端 TUI 界面
bp shell                               # 交互式 Shell
bp vault list|add <名> [--hint]|rm <名>|import <路径> [-n 名]|default [名]
                                       # 保险库管理；default 查看/设置默认库
```

全局参数 `-v/--vault <名>` 指定保险库（在子命令前后均可）。不指定时：默认库（`bp vault default`）→ 注册表第一个。

`<ID或标题>` 查询语义：先精确匹配 ID，否则按标题模糊匹配（不区分大小写）；多个命中会列出让您选编号（脚本场景见下文）。

## 脚本化 / 非交互调用

所有会读输入的命令都支持两种非交互方式，供自动化与 AI 工作流使用：

**1. 管道喂输入**（按提示顺序，一行一个）：

```bash
# init 的两次密码输入
printf 'MyPass123!x\nMyPass123!x\n' | bp init -n personal

# rm 的 y/n 确认
printf 'y\n' | bp rm GitHub
```

**2. `BP_INPUT` 环境变量**（`\n` 分隔的应答队列，优先级高于 stdin）：

```bash
# add 流程：标题/用户名/密码/URL/分类/备注
BP_INPUT=$'GitHub\nme@example.com\nghp_xxx\nhttps://github.com\n\n工作' bp add

# 多匹配时回答选择编号（第 1 行是选号，其余是主密码）
BP_INPUT=$'2\nMyPass123!x' bp get Dev
```

主密码（`主密码: ` 提示）也走同一队列。`bp gen` 完全无交互，直接产出到 stdout。

## 输出约定

- 结果走 stdout（`bp gen` 输出纯密码本体，方便 `$(...)` 捕获）；错误走 stderr，格式 `错误: ...`，退出码 1。
- `bp get` 会把明文密码打到 stdout——给用户看时提醒这一点；复制场景用 `bp get -c`（进剪贴板，不落屏）。

## 示例

```bash
bp init -n work --hint "公司账号"        # 建库
bp list -s github                        # 搜条目
bp get GitHub -c                         # 密码进剪贴板
bp gen -l 24 --no-ambig                  # 生成 24 位无可读歧义密码
bp gen -p -w 5 --separator .             # 5 词口令，点号分隔
bp totp GitHub                           # TOTP: 123456 (17s)
bp check GitHub                          # 查该条目密码是否泄露
bp vault import ./backup.bps -n backup   # 导入 .bps 保险库文件
```

## 注意

- `bp rm` 是软删除（进回收站，`bp restore` 可恢复）；`bp vault rm` 删整个保险库，**不可恢复**。
- 彻底删除条目、导出 JSON/CSV 等在桌面端操作（CLI 无这些命令）。
- 每个读写命令都会提示主密码并即时解锁/保存，不存在后台驻留进程。
