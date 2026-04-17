# Changelog

本文件记录 byte-pass 的所有重要变更。

格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/)，
版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

## [0.1.0] - 2026-07-28

### 新增

#### 核心功能
- 创建 Cargo workspace 结构（core、cli、src-tauri）
- 实现 Argon2id 密钥派生
- 实现 XChaCha20-Poly1305 加解密
- 实现 Vault 文件管理（创建、加载、保存、解锁、锁定）
- 实现条目 CRUD 操作（新增、编辑、删除、搜索）
- 实现密码生成器（随机密码、口令短语）
- 实现 TOTP 验证码生成
- 实现剪贴板操作（复制、定时清空）
- 实现自动锁定功能
- 实现文件 advisory 锁
- 实现主密码提示功能
- 实现数据验证规则
- 实现配置管理

#### CLI
- 实现 bp 命令行工具
- 支持子命令：init、list、get、add、edit、rm、gen、totp、tui
- 实现 TUI 终端界面

#### 桌面 GUI
- 实现解锁页（创建/输入主密码）
- 实现列表页（搜索 + 分类侧栏 + 条目卡片）
- 实现条目详情/编辑页
- 实现密码生成器页
- 实现设置页

#### 安全
- 密码强度检测
- HIBP 泄露检测
- 安全擦除（zeroize）
- 文件锁保护

### 变更
- 无

### 修复
- 无

### 移除
- 无

## [0.0.1] - 2026-07-27

### 新增
- 项目初始化
- PRD 文档编写
