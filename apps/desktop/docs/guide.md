# 快速开始

## 安装

CICBYTE 提供 CLI（`cic`）与桌面端两种使用方式。

```bash
# 构建 CLI
cargo build -p cic
# 可执行文件位于 target/debug/cic（release 构建用 target/release/cic）
```

## 初始化

首次运行会自动在 `~/.cicbyte/byte-app/`（或 `$CICBYTE_HOME`）下创建数据目录。

```bash
cic --version
```

## 添加 Registry 并同步

```bash
# 添加一个 Registry 源
cic registry add my-registry https://example.com/registry/

# 同步：拉取 index.yaml + 增量下载 manifest 到本地缓存
cic sync
```

## 浏览与安装应用

```bash
# 列出应用商店全部应用（多源合并）
cic apps

# 按分类筛选
cic apps --category cli

# 安装（git clone / cargo install / docker pull）
cic install <app-id>

# 查看已安装
cic installed
```

## 启动与停止

```bash
# 启动：执行 manifest 的 runtime.command，记 pid/port
cic start <app-id>

# 查看状态
cic status <app-id>

# 停止
cic stop <app-id>
```

## 扫描项目生成草稿

```bash
# 启发式推断 package.json / Cargo.toml / git remote，输出 manifest 草稿
cic scan ./my-project --output my-project.yaml
```

审阅后放入 Registry 的 `manifests/` 目录即可被 `cic sync` 拉取。

## 数据目录

默认 `~/.cicbyte/byte-app/`，可用 `CICBYTE_HOME` 环境变量覆盖。

| 路径 | 内容 |
| --- | --- |
| `data/store/<registry>/` | Registry 缓存（index + manifests） |
| `data/installed/<cat>/<id>/` | git 安装的应用代码 |
| `data/db/cicbyte.db` | SQLite（registries + installed_apps） |
| `data/logs/<id>.log` | 应用运行日志 |
