//! Tauri 命令（ByteLog Desktop 薄客户端）
//!
//! 通过 reqwest 直连远程 bytelog REST API。当前含：
//! - system：系统级（健康检查、数据目录、打开文件夹/URL）
//! - wallpaper：本地壁纸管理（外壳能力）
//! F1a 起追加 connection（auth）命令，F2+ 追加业务域命令。

pub mod system;
pub mod wallpaper;
