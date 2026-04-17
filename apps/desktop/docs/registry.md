# Registry 协议

CICBYTE 通过 HTTP 拉取 Registry。一个 Registry 是一个可公开访问的目录，包含：

- `index.yaml` — 应用清单（版本 + 应用摘要列表）
- `manifests/<id>.yaml` — 每个应用的完整 manifest

## index.yaml

```yaml
schema: v1
version: "2026-07-01"
apps:
  - id: my-app
    name: My App
    category: cli
    version: 1.0.0
    description: 一个示例应用
```

`version` 用于增量更新：只有当某个应用的 version 变化时，才会重新下载它的 manifest。

## manifests/&lt;id&gt;.yaml

```yaml
schema: v1
id: my-app
name: My App
version: 1.0.0
category: cli
install:
  - method: git
    url: https://github.com/me/my-app
    ref: main
  - method: cargo
    crate_name: my-app
runtime:
  command: my-app --serve
  ports:
    - "8080"
  env:
    - key: LOG_LEVEL
      default: info
deploy:
  docker: docker run -d my-app
docs:
  home: https://github.com/me/my-app
tags: [rust, cli]
```

### install.method

- `git` — `git clone <url>`，可选 `ref`（分支 / tag / commit）
- `cargo` — `cargo install <crate_name>`，可选 `registry`
- `docker` — `docker pull <image>:<tag>`

manifest 的 `install` 是数组，可声明多种安装方式；`cic install --method` 指定其一，默认取首个。

### runtime

- `command` — 启动命令，经 shell 执行（Windows `cmd /C`，Unix `sh -c`）
- `ports` — 声明端口，启动前做冲突预检并记录到 `installed_apps`
- `env` — 环境变量，注入每个 `default` 值

### 其他字段

- `category` — 自由分类（如 cli / web / service / tool），用于 `cic apps --category` 筛选
- `deploy.docker` — 部署提示命令（展示用）
- `docs.home` — 文档/主页 URL
- `tags` — 标签数组

## 多源合并

可同时添加多个 Registry，各自设置 `priority`（数值越大越优先）。同 id 的应用在 `cic apps` 列表中按优先级去重，高优先级源的版本胜出。
