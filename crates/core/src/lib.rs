//! byte-pass-core: 密码管理器核心库
//!
//! 提供加密、解密、vault 管理、条目 CRUD 等核心功能。
//! 不包含任何 UI 依赖，可被 CLI、TUI、桌面端共用。

pub mod crypto;
pub mod vault;
pub mod model;
pub mod commands;
pub mod error;

pub use error::{Error, Result};
pub use model::{Entry, VaultHeader, EntryInput, CommonField, CommonFieldInput, SearchQuery, PasswordOptions, Config};
