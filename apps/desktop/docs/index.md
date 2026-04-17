---
layout: home

hero:
  name: CICBYTE
  text: 协议驱动的应用市场
  tagline: 用 Registry 协议统一管理你的个人开发项目 — 同步、安装、运行
  actions:
    - theme: brand
      text: 快速开始
      link: /guide
    - theme: alt
      text: CLI 命令
      link: /cli

features:
  - title: Registry 同步
    details: HTTP 拉取 index + 增量下载 manifest，多源按优先级合并去重。
  - title: 一键安装
    details: 按 manifest 执行 git clone / cargo install / docker pull，自动记录版本与路径。
  - title: 进程管理
    details: cic start/stop 拉起应用，记录 pid/port，日志 tee 到文件；端口冲突预检。
  - title: MCP 集成
    details: 内嵌 MCP 服务器，9 个工具供 Cursor / Claude Desktop 查询与安装应用。
  - title: 项目扫描
    details: cic scan 启发式推断 package.json / Cargo.toml / git remote，生成 manifest 草稿。
  - title: 桌面端
    details: Vue 3 + Tauri 桌面应用，应用商店 / 注册中心 / 已安装 可视化管理。
---
